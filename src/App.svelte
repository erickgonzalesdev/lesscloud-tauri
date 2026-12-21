<script lang="ts">
  import { onMount } from "svelte";
  import Shell from "./lib/Shell.svelte";
  import {
    api,
    statusLine,
    type ContainerRow,
    type Engine,
    type ImageRow,
    type License,
    type Mount,
    type NetInterface,
    type Overview,
    type ServiceStatus,
    type VolumeRow,
  } from "./lib/api";
  import { defaultBindings, type Command } from "./lib/keys";
  import Lessorg from "./apps/Lessorg.svelte";
  import Northline from "./apps/Northline.svelte";
  import Trainer from "./apps/Trainer.svelte";
  import GridSynth from "./apps/GridSynth.svelte";

  type Theme = "light" | "dark" | "system";

  let path = $state(location.pathname);
  let theme = $state<Theme>("system");
  let license = $state<License | null>(null);
  let overview = $state<Overview | null>(null);
  let engine = $state<Engine | null>(null);
  let services = $state<ServiceStatus[]>([]);
  let service = $state<ServiceStatus | null>(null);
  let logs = $state("");
  let mounts = $state<Mount[]>([]);
  let interfaces = $state<NetInterface[]>([]);
  let containers = $state<ContainerRow[]>([]);
  let images = $state<ImageRow[]>([]);
  let volumes = $state<VolumeRow[]>([]);
  let error = $state("");
  let missing = $state(false);
  let notice = $state("");
  let deployId = $state("");
  let deployName = $state("");
  let deployImage = $state("");
  let deployPort = $state("");
  let deployCommand = $state("");
  let deployVolume = $state("");
  let deployContainerPort = $state("");
  let deployHealth = $state("");
  let pullName = $state("");
  let compose = $state("");

  const appPaths: Record<string, string> = {
    "/lessorg": "lessorg",
    "/website-builder": "website-builder",
    "/trainer": "trainer",
    "/grid-synth": "grid-synth",
  };
  let hostedApp = $state("");
  const launchId = $derived(path.startsWith("/launch/") ? path.slice(8).split("/")[0] : "");
  const hostApp = $derived(launchId || hostedApp);
  const inApp = $derived(Boolean(hostApp));
  const appPath = $derived(launchId ? path.replace(`/launch/${launchId}`, appRoot(launchId)) : path);
  const serviceId = $derived.by(() => {
    if (hostApp) return "";
    if (path.startsWith("/apps/")) return path.slice(6).split("/")[0];
    for (const [prefix, id] of Object.entries(appPaths)) {
      if (path === prefix || path.startsWith(`${prefix}/`)) return id;
    }
    return "";
  });
  const shellTags = $derived.by(() => {
    if (!hostApp) return [];
    const href = (path: string) => (launchId ? launchHref(launchId, path) : path);
    if (hostApp === "grid-synth") {
      return [
        { key: "1", name: "pattern", href: href("/grid-synth") },
        { key: "2", name: "instrument", href: href("/grid-synth/instrument") },
        { key: "3", name: "order", href: href("/grid-synth/order") },
        { key: "4", name: "songs", href: href("/grid-synth/songs") },
      ];
    }
    if (hostApp === "lessorg") {
      return [
        { key: "1", name: "outline", href: href("/lessorg") },
        { key: "2", name: "tags", href: href("/lessorg/tags") },
      ];
    }
    if (hostApp === "website-builder") return [{ key: "1", name: "sites", href: href("/website-builder") }];
    return [{ key: "1", name: "trainer", href: href("/trainer") }];
  });
  const barStatus = $derived.by(() => {
    const parts: string[] = [];
    if (overview) parts.push(statusLine(overview.host));
    if (engine) parts.push(engine.kind);
    const running = services.filter((item) => item.state === "running").length;
    if (services.length) parts.push(`${running}/${services.length} up`);
    return parts.join(" · ");
  });

  const commands = $derived.by((): Command[] => {
    if (hostApp) {
      const themeValues = [
        { name: "light", desc: "Light theme" },
        { name: "dark", desc: "Dark theme" },
        { name: "system", desc: "System theme" },
      ];
      const list: Command[] = [
        { name: "theme", desc: ":theme light|dark|system", values: themeValues },
        { name: "help", desc: "Key help" },
      ];
      if (hostApp === "website-builder") {
        list.unshift(
          { name: "write", desc: "Save file / content / ops", aliases: ["w"] },
          { name: "build", desc: "Build Hugo preview", aliases: ["b"] },
          { name: "preview", desc: "Reload or toggle preview", aliases: ["p"] },
          { name: "desk", desc: "Sites desk", aliases: ["sites", "q"] },
          { name: "new", desc: "Name a new site" },
          { name: "edit", desc: ":e path — open a source file", aliases: ["e"] },
          { name: "set", desc: ":set field value" },
          { name: "get", desc: ":get field" },
          { name: "fields", desc: "List site fields", aliases: ["settings"] },
          { name: "source", desc: "Source view" },
          { name: "content", desc: "Content view" },
          { name: "ops", desc: "Ops view" },
        );
      }
      if (hostApp === "grid-synth") {
        list.unshift(
          { name: "pattern", desc: "Pattern" },
          { name: "instrument", desc: "Instrument" },
          { name: "order", desc: "Order" },
          { name: "songs", desc: "Songs" },
        );
      }
      return list;
    }
    const serviceValues = services.map((item) => ({ name: item.id, desc: `${item.name} · ${item.state}` }));
    const catalogValues = [
      { name: "lessorg", desc: "lessorg" },
      { name: "website-builder", desc: "Northline" },
      { name: "trainer", desc: "trainer" },
      { name: "grid-synth", desc: "grid-synth" },
    ];
    const themeValues = [
      { name: "light", desc: "Light theme" },
      { name: "dark", desc: "Dark theme" },
      { name: "system", desc: "System theme" },
    ];
    const list: Command[] = [
      { name: "instance", desc: "Instance overview", aliases: ["home"] },
      { name: "apps", desc: "Services on this host" },
      { name: "deploy", desc: "Deploy a service" },
      { name: "storage", desc: "Mounts" },
      { name: "network", desc: "Interfaces" },
      { name: "containers", desc: "Containers" },
      { name: "images", desc: "Images" },
      { name: "volumes", desc: "Volumes" },
      { name: "lessorg", desc: "lessorg service page" },
      { name: "northline", desc: "Northline service page", aliases: ["website-builder"] },
      { name: "trainer", desc: "trainer service page" },
      { name: "grid-synth", desc: "grid-synth service page" },
      { name: "launch", desc: ":launch [service]", values: serviceValues },
      { name: "install", desc: ":install app", values: catalogValues },
      { name: "start", desc: ":start [service]", values: serviceValues },
      { name: "stop", desc: ":stop [service]", values: serviceValues },
      { name: "restart", desc: ":restart [service]", values: serviceValues },
      { name: "logs", desc: ":logs [service]", values: serviceValues },
      { name: "pull", desc: ":pull image" },
      { name: "deploy", desc: ":deploy id image host-port container-port" },
      { name: "remove", desc: ":remove service", aliases: ["rm"], values: serviceValues },
      { name: "compose", desc: "Show the service compose file", values: serviceValues },
      { name: "theme", desc: ":theme light|dark|system", values: themeValues },
      { name: "help", desc: "Key help" },
    ];
    for (const item of services) list.push({ name: item.id, desc: `${item.name} · ${item.state}` });
    return list;
  });

  function applyTheme(next: Theme) {
    theme = next;
    localStorage.setItem("theme", next);
    const dark = next === "dark" || (next === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.classList.toggle("dark", dark);
  }

  function appRoot(id: string) {
    if (id === "website-builder") return "/website-builder";
    return `/${id}`;
  }

  function launchHref(id: string, href: string) {
    const root = appRoot(id);
    if (href === root || href === `${root}/`) return `/launch/${id}`;
    if (href.startsWith(`${root}/`)) return `/launch/${id}${href.slice(root.length)}`;
    return href;
  }

  function go(href: string, event?: MouseEvent) {
    if (event) {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
      event.preventDefault();
    }
    if (launchId && href.startsWith("/")) href = launchHref(launchId, href);
    history.pushState({}, "", href);
    path = href;
    notice = "";
    void load();
  }

  async function load() {
    error = "";
    missing = false;
    service = null;
    try {
      license = await api.license();
      if (!license.allowed) return;
      if (!hostedApp && !launchId) {
        const host = await api.host();
        if (host.kind === "app" && host.id) {
          hostedApp = host.id;
          if (path === "/") {
            const root = host.path || appRoot(host.id);
            history.replaceState({}, "", root);
            path = root;
          }
        }
      }
      if (hostedApp || launchId) {
        document.title = `${hostApp} · lesscloud`;
        return;
      }
      overview = await api.overview();
      engine = await api.engine();
      services = await api.services();
      if (inApp) {
        document.title = `${path.split("/")[1]} · lesscloud`;
        return;
      }
      if (path === "/apps" || path === "/") services = await api.services();
      else if (serviceId) {
        try {
          service = await api.service(serviceId);
          logs = (await api.logs(serviceId)).logs;
          compose = (await api.compose(serviceId)).compose;
        } catch {
          missing = true;
        }
      } else if (path === "/storage") mounts = await api.storage();
      else if (path === "/network") interfaces = await api.network();
      else if (path === "/containers") containers = await api.containers();
      else if (path === "/images") images = await api.images();
      else if (path === "/volumes") volumes = await api.volumes();
      else if (path !== "/" && path !== "/deploy" && path !== "/apps") missing = true;
    } catch (err) {
      error = err instanceof Error ? err.message : "The panel did not answer.";
    }
    document.title = `${titleFor(path)} · lesscloud`;
  }

  function titleFor(current: string): string {
    if (current === "/") return "Instance";
    return current.replace(/^\//, "") || "lesscloud";
  }

  function bar(pct: number | null): string {
    if (pct == null) return "[----------]";
    const filled = pct <= 0 ? 0 : Math.max(1, Math.min(10, Math.round(pct / 10)));
    return `[${"#".repeat(filled)}${"-".repeat(10 - filled)}]`;
  }

  function selectedId(): string {
    const active = document.activeElement?.closest<HTMLElement>("[data-id]");
    return active?.dataset.id || serviceId || services[0]?.id || "";
  }

  async function launch(id: string) {
    if (!id) return "No service selected.";
    try {
      const result = await api.launch(id);
      window.open(result.url, "_blank", "noopener");
      notice = `launch ${id}`;
      return `launch ${id}`;
    } catch (err) {
      const message = err instanceof Error ? err.message : "The service is stopped.";
      notice = message;
      return message;
    }
  }

  async function act(action: "start" | "stop" | "restart", id: string) {
    if (!id) return "No service selected.";
    notice = `${action} ${id}`;
    try {
      if (action === "start") await api.start(id);
      if (action === "stop") await api.stop(id);
      if (action === "restart") await api.restart(id);
      await load();
      notice = `${action} ${id}`;
      return `${action} ${id}`;
    } catch (err) {
      return err instanceof Error ? err.message : "The host refused that.";
    }
  }

  async function run(raw: string): Promise<string | void> {
    const [cmd, ...rest] = raw.split(/\s+/);
    const arg = rest.join(" ");
    if (hostApp) {
      if (cmd === "theme" && (arg === "light" || arg === "dark" || arg === "system")) {
        applyTheme(arg);
        return `theme ${arg}`;
      }
      if (cmd === "help") return "Press ? for keys.";
      return `unknown ${cmd}`;
    }
    const routes: Record<string, string> = {
      instance: "/",
      home: "/",
      apps: "/apps",
      deploy: "/deploy",
      storage: "/storage",
      network: "/network",
      containers: "/containers",
      images: "/images",
      volumes: "/volumes",
      lessorg: "/apps/lessorg",
      northline: "/apps/website-builder",
      "website-builder": "/apps/website-builder",
      trainer: "/apps/trainer",
      "grid-synth": "/apps/grid-synth",
    };
    if (cmd === "deploy" && arg) {
      const [id, image, port, containerPort, volume] = rest;
      if (!id || !image) return "usage: deploy id image [host-port] [container-port] [volume]";
      try {
        const created = await api.deploy({
          id,
          name: id,
          image,
          port: Number(port) || 0,
          container_port: Number(containerPort) || 0,
          command: "",
          volume: volume || "",
        });
        go(`/apps/${created.id}`);
        return `deployed ${created.id}`;
      } catch (err) {
        return err instanceof Error ? err.message : "Deploy failed.";
      }
    }
    if (routes[cmd]) {
      go(routes[cmd]);
      return;
    }
    if (services.some((item) => item.id === cmd)) {
      go(`/apps/${cmd}`);
      return;
    }
    if (cmd === "launch") return launch(arg || selectedId());
    if (cmd === "install" && arg) {
      try {
        const created = await api.install(arg);
        await load();
        go(`/apps/${created.id}`);
        return `installed ${created.id}`;
      } catch (err) {
        return err instanceof Error ? err.message : "Install failed.";
      }
    }
    if (cmd === "start" || cmd === "stop" || cmd === "restart") return act(cmd, arg || selectedId());
    if (cmd === "logs") {
      go(`/apps/${arg || selectedId()}`);
      return;
    }
    if (cmd === "remove" || cmd === "rm") {
      const id = arg || selectedId();
      if (!id) return "No service selected.";
      try {
        await api.remove(id);
        go("/apps");
        return `removed ${id}`;
      } catch (err) {
        return err instanceof Error ? err.message : "Remove failed.";
      }
    }
    if (cmd === "compose") {
      go(`/apps/${arg || selectedId()}`);
      return;
    }
    if (cmd === "pull") {
      if (!arg) {
        go("/images");
        return;
      }
      try {
        const result = await api.pull(arg);
        await load();
        return result.detail;
      } catch (err) {
        return err instanceof Error ? err.message : "Pull failed.";
      }
    }
    if (cmd === "theme" && (arg === "light" || arg === "dark" || arg === "system")) {
      applyTheme(arg);
      return `theme ${arg}`;
    }
    if (cmd === "new") {
      go("/website-builder");
      return "Name the site and add it.";
    }
    if (cmd === "help") return "Press ? for keys.";
    return `unknown ${cmd}`;
  }

  async function deploy(event: Event) {
    event.preventDefault();
    try {
      const created = await api.deploy({
        id: deployId,
        name: deployName || deployId,
        image: deployImage,
        port: Number(deployPort) || 0,
        container_port: Number(deployContainerPort) || 0,
        health: deployHealth,
        command: deployCommand,
        volume: deployVolume,
      });
      deployId = "";
      go(`/apps/${created.id}`);
    } catch (err) {
      notice = err instanceof Error ? err.message : "Deploy failed.";
    }
  }

  async function pull(event: Event) {
    event.preventDefault();
    try {
      notice = (await api.pull(pullName)).detail;
      pullName = "";
      images = await api.images();
    } catch (err) {
      notice = err instanceof Error ? err.message : "Pull failed.";
    }
  }

  onMount(() => {
    const saved = localStorage.getItem("theme");
    if (saved === "light" || saved === "dark" || saved === "system") applyTheme(saved);
    else applyTheme("system");
    const onPop = () => {
      path = location.pathname;
      void load();
    };
    window.addEventListener("popstate", onPop);
    void load();
    const timer = window.setInterval(() => {
      if (!inApp) void load();
    }, 8000);
    return () => {
      window.removeEventListener("popstate", onPop);
      window.clearInterval(timer);
    };
  });
</script>

<Shell brand={hostApp ? (hostApp === "website-builder" ? "Northline" : hostApp) : "lesscloud"} path={hostApp ? appPath : path} tags={shellTags} status={hostApp ? "app" : barStatus} bindings={hostApp ? [] : defaultBindings} {commands} {go} {run}>
  {#if license && !license.allowed}
    <h1 class="mt-4 text-xl font-semibold">License</h1>
    <p class="text-sm text-muted-foreground">{license.detail}</p>
  {:else if error}
    <h1 class="mt-4 text-xl font-semibold">Instance</h1>
    <p class="text-muted-foreground">{error}</p>
  {:else if missing}
    <h1 class="mt-4 text-xl font-semibold">Not found</h1>
    <p class="text-muted-foreground">That page is not on this instance.</p>
  {:else if hostApp === "lessorg"}
    <Lessorg path={appPath} {go} />
  {:else if hostApp === "website-builder"}
    <Northline path={appPath} {go} />
  {:else if hostApp === "trainer"}
    <Trainer />
  {:else if hostApp === "grid-synth"}
    <GridSynth path={appPath} {go} />
  {:else if path === "/" && overview}
    <h1 class="mt-2 mb-3 text-xl font-semibold">Instance</h1>
    <div class="dash-grid">
      <section class="dash-block" aria-labelledby="dash-host">
        <h2 id="dash-host" class="dash-head">Host</h2>
        <p class="dash-row"><span>host</span><span>{overview.host.hostname}</span></p>
        <p class="dash-row"><span>uptime</span><span>{overview.host.uptime || "—"}</span></p>
        <p class="dash-row"><span>load</span><span>{overview.host.load || "—"}</span></p>
        <p class="dash-row"><span>cpus</span><span>{overview.host.cpus}</span></p>
      </section>
      <section class="dash-block" aria-labelledby="dash-perf">
        <h2 id="dash-perf" class="dash-head">Performance</h2>
        <p class="dash-row"><span>cpu</span><span>{bar(overview.host.cpu_pct)} {overview.host.cpu_pct == null ? "—" : `${overview.host.cpu_pct}%`}</span></p>
        <p class="dash-row"><span>memory</span><span>{bar(overview.host.memory_pct)} {overview.host.memory_pct}% · {overview.host.memory || "—"}</span></p>
        <p class="dash-row"><span>disk</span><span>{bar(overview.host.disk_pct)} {overview.host.disk_pct}% · {overview.host.disk || "—"}{overview.host.disk_mount ? ` · ${overview.host.disk_mount}` : ""}</span></p>
      </section>
      <section class="dash-block" aria-labelledby="dash-net">
        <h2 id="dash-net" class="dash-head">Network</h2>
        {#each overview.host.links as link}
          <p class="dash-row"><span>{link.name}</span><span>in {link.rx} · out {link.tx}</span></p>
        {:else}
          <p class="dash-row"><span>links</span><span>—</span></p>
        {/each}
      </section>
      <section class="dash-block" aria-labelledby="dash-services">
        <h2 id="dash-services" class="dash-head">Services {overview.running} of {overview.known} running</h2>
        {#each services as item}
          <p class="dash-row"><span>{item.name}</span><span>{item.state}</span></p>
        {/each}
      </section>
      <section class="dash-block" aria-labelledby="dash-inventory">
        <h2 id="dash-inventory" class="dash-head">Inventory</h2>
        <p class="dash-row"><span>mounts</span><span>{overview.mounts}</span></p>
        <p class="dash-row"><span>interfaces</span><span>{overview.interfaces}</span></p>
        <p class="dash-row"><span>engine</span><span>{engine?.kind || "—"}</span></p>
      </section>
    </div>
  {:else if path === "/apps"}
    <h1 class="mt-2 mb-3 text-xl font-semibold">Apps</h1>
    {#each services as item}
      <button class="nav-row" data-nav data-id={item.id} type="button" onclick={() => go(`/apps/${item.id}`)}>
        <span>{item.name}<span class="text-muted-foreground"> · {item.path || item.image}</span></span>
        <span class="text-muted-foreground">{item.state} · {item.engine}</span>
      </button>
    {/each}
  {:else if service}
    <h1 class="mt-2 mb-1 text-xl font-semibold">{service.name}</h1>
    <p class="mb-3 text-sm text-muted-foreground">{service.state} · {service.detail} · {service.engine} · {service.container}</p>
    {#if notice}<p class="mb-3 text-sm">{notice}</p>{/if}
    <div class="mb-4 flex flex-wrap gap-3 text-sm">
      <button class="underline" data-nav type="button" onclick={() => void launch(service!.id)}>Open</button>
      <button class="underline" data-nav type="button" onclick={() => void act("start", service!.id)}>Start</button>
      <button class="underline" data-nav type="button" onclick={() => void act("stop", service!.id)}>Stop</button>
      <button class="underline" data-nav type="button" onclick={() => void act("restart", service!.id)}>Restart</button>
      {#if !service.catalog}
        <button class="underline" data-nav type="button" onclick={() => void run(`remove ${service!.id}`)}>Remove</button>
      {/if}
    </div>
    <p class="text-sm">Image {service.image}</p>
    <p class="text-sm">Command {service.command.join(" ") || "image default"}</p>
    <p class="text-sm">Ports {service.ports.map((port) => `${port.host}:${port.container}`).join(", ") || "none"}</p>
    <p class="mb-3 text-sm">Volumes {service.volumes.map((volume) => `${volume.name}:${volume.target}`).join(", ") || "none"}</p>
    <h2 class="mb-2 text-sm font-semibold">Logs</h2>
    <pre class="overflow-auto border p-3 font-mono text-xs whitespace-pre-wrap">{logs || "No logs yet."}</pre>
    <h2 class="mt-4 mb-2 text-sm font-semibold">compose.yaml</h2>
    <pre class="overflow-auto border p-3 font-mono text-xs whitespace-pre-wrap">{compose || "No compose file."}</pre>
    <p class="mt-3 text-sm text-muted-foreground">s start · x stop · r restart · o launch, then name a service</p>
  {:else if path === "/deploy"}
    <h1 class="mt-2 mb-2 text-xl font-semibold">Deploy</h1>
    <p class="mb-4 max-w-[66ch] text-sm text-muted-foreground">Create a service from an image. On a Docker host the panel creates the container, publishes the port, and mounts the volume. Without Docker it supervises the command as a process.</p>
    <form class="grid max-w-xl gap-2 text-sm" onsubmit={deploy}>
      <label>Id <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployId} required /></label>
      <label>Name <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployName} /></label>
      <label>Image <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployImage} placeholder="lesscloud-panel:latest" /></label>
      <label>Host port <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployPort} placeholder="9200" /></label>
      <label>Container port <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployContainerPort} placeholder="8080" /></label>
      <label>Health path <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployHealth} placeholder="/up" /></label>
      <label>Command <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployCommand} placeholder="panel --service lessorg" /></label>
      <label>Volume <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={deployVolume} placeholder="service-data" /></label>
      <div><button class="border px-2 py-1" type="submit">Deploy</button></div>
    </form>
    {#if notice}<p class="mt-3 text-sm">{notice}</p>{/if}
  {:else if path === "/storage"}
    <h1 class="mt-2 mb-3 text-xl font-semibold">Storage</h1>
    {#each mounts as mount}
      <button class="nav-row" data-nav type="button"><span>{mount.path}</span><span class="text-muted-foreground">{mount.fstype} · {mount.used} / {mount.size}</span></button>
    {/each}
  {:else if path === "/network"}
    <h1 class="mt-2 mb-3 text-xl font-semibold">Network</h1>
    {#each interfaces as iface}
      <button class="nav-row" data-nav type="button"><span>{iface.name}</span><span class="text-muted-foreground">{iface.state} · {iface.addresses}</span></button>
    {/each}
  {:else if path === "/containers"}
    <h1 class="mt-2 mb-3 text-xl font-semibold">Containers</h1>
    <p class="mb-3 text-sm"><a href="/images" onclick={(event) => go("/images", event)}>Images</a> · <a href="/volumes" onclick={(event) => go("/volumes", event)}>Volumes</a></p>
    {#each containers as item}
      <button class="nav-row" data-nav data-id={item.name} type="button"><span>{item.name}</span><span class="text-muted-foreground">{item.state} · {item.image} · {item.ports}</span></button>
    {/each}
  {:else if path === "/images"}
    <h1 class="mt-2 mb-3 text-xl font-semibold">Images</h1>
    <form class="mb-4 flex gap-2 text-sm" onsubmit={pull}>
      <input class="border bg-transparent px-2 py-1" bind:value={pullName} placeholder="image:tag" aria-label="Image" />
      <button class="border px-2 py-1" type="submit">Pull</button>
    </form>
    {#if notice}<p class="mb-3 text-sm">{notice}</p>{/if}
    {#each images as item}
      <button class="nav-row" data-nav type="button"><span>{item.tags}</span><span class="text-muted-foreground">{item.id} · {item.size}</span></button>
    {:else}
      <p class="text-sm text-muted-foreground">{engine?.kind === "docker" ? "No images." : "Images appear when the Docker engine is available."}</p>
    {/each}
  {:else if path === "/volumes"}
    <h1 class="mt-2 mb-3 text-xl font-semibold">Volumes</h1>
    {#each volumes as item}
      <button class="nav-row" data-nav type="button"><span>{item.name}</span><span class="text-muted-foreground">{item.driver} · {item.mount}</span></button>
    {/each}
  {/if}
</Shell>
