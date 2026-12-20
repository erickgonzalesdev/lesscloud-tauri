<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import * as Card from "$lib/components/ui/card/index.js";
  import * as Table from "$lib/components/ui/table/index.js";
  import { api, statusLine, type AppStatus, type License, type Mount, type NetInterface, type Overview } from "./lib/api";
  import Lessorg from "./apps/Lessorg.svelte";
  import Northline from "./apps/Northline.svelte";
  import Trainer from "./apps/Trainer.svelte";
  import GridSynth from "./apps/GridSynth.svelte";

  type Crumb = { name: string; href?: string };
  type Theme = "light" | "dark" | "system";

  let path = $state(location.pathname);
  let theme = $state<Theme>("system");
  let license = $state<License | null>(null);
  let overview = $state<Overview | null>(null);
  let apps = $state<AppStatus[]>([]);
  let app = $state<AppStatus | null>(null);
  let mounts = $state<Mount[]>([]);
  let interfaces = $state<NetInterface[]>([]);
  let error = $state("");
  let missing = $state(false);

  const inApp = $derived(
    path === "/lessorg" || path.startsWith("/lessorg/") ||
    path === "/website-builder" || path.startsWith("/website-builder/") ||
    path === "/trainer" || path.startsWith("/trainer/") ||
    path === "/grid-synth" || path.startsWith("/grid-synth/"),
  );
  const crumbs = $derived(crumbsFor(path, app?.name));
  const title = $derived(titleFor(path, app?.name, missing));

  function crumbsFor(current: string, appName?: string): Crumb[] {
    if (current === "/") return [];
    if (current === "/apps") return [{ name: "Apps" }];
    if (current.startsWith("/apps/")) return [{ name: "Apps", href: "/apps" }, { name: appName || current.slice(6) }];
    if (current === "/storage") return [{ name: "Storage" }];
    if (current === "/network") return [{ name: "Network" }];
    if (current === "/lessorg" || current.startsWith("/lessorg/")) return [{ name: "Apps", href: "/apps" }, { name: "lessorg" }];
    if (current === "/website-builder" || current.startsWith("/website-builder/")) return [{ name: "Apps", href: "/apps" }, { name: "Northline" }];
    if (current === "/trainer" || current.startsWith("/trainer/")) return [{ name: "Apps", href: "/apps" }, { name: "trainer" }];
    if (current === "/grid-synth" || current.startsWith("/grid-synth/")) return [{ name: "Apps", href: "/apps" }, { name: "grid-synth" }];
    return [{ name: "Not found" }];
  }

  function titleFor(current: string, appName: string | undefined, notFound: boolean): string {
    if (notFound) return "Not found";
    if (current === "/") return "Instance";
    if (current === "/apps") return "Apps";
    if (current.startsWith("/apps/")) return appName || "App";
    if (current.startsWith("/lessorg")) return "lessorg";
    if (current.startsWith("/website-builder")) return "Northline";
    if (current.startsWith("/trainer")) return "trainer";
    if (current.startsWith("/grid-synth")) return "grid-synth";
    if (current === "/storage") return "Storage";
    if (current === "/network") return "Network";
    return "lesscloud";
  }

  function applyTheme(next: Theme) {
    theme = next;
    localStorage.setItem("theme", next);
    const dark = next === "dark" || (next === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.classList.toggle("dark", dark);
  }

  function go(href: string, event?: MouseEvent) {
    if (event) {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
      event.preventDefault();
    }
    history.pushState({}, "", href);
    path = href;
    void load();
  }

  async function load() {
    error = "";
    missing = false;
    app = null;
    try {
      license = await api.license();
      if (!license.allowed) return;
      if (inApp) {
        document.title = `${title} · lesscloud`;
        return;
      }
      if (path === "/") overview = await api.overview();
      else if (path === "/apps") apps = await api.apps();
      else if (path.startsWith("/apps/")) {
        const id = path.slice(6);
        try {
          app = await api.app(id);
        } catch {
          missing = true;
        }
      } else if (path === "/storage") mounts = await api.storage();
      else if (path === "/network") interfaces = await api.network();
      else missing = true;
    } catch (err) {
      error = err instanceof Error ? err.message : "The panel did not answer.";
    }
    document.title = `${titleFor(path, app?.name, missing)} · lesscloud`;
  }

  onMount(() => {
    const saved = localStorage.getItem("theme");
    if (saved === "light" || saved === "dark" || saved === "system") applyTheme(saved);
    else applyTheme("system");
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const onScheme = () => {
      if (theme === "system") applyTheme("system");
    };
    media.addEventListener("change", onScheme);
    const onPop = () => {
      path = location.pathname;
      void load();
    };
    window.addEventListener("popstate", onPop);
    void load();
    return () => {
      media.removeEventListener("change", onScheme);
      window.removeEventListener("popstate", onPop);
    };
  });
</script>

<a class="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:bg-background focus:px-2 focus:py-1" href="#content">Skip to content</a>
<header class="border-b">
  <div class="mx-auto flex w-[min(72rem,calc(100%-2rem))] flex-wrap items-baseline gap-2 py-3">
    <a class="font-semibold no-underline" href="/" aria-current={path === "/" ? "page" : undefined} onclick={(event) => go("/", event)}>lesscloud</a>
    {#if crumbs.length}
      <nav class="flex flex-wrap items-baseline gap-2" aria-label="Where you are">
        {#each crumbs as crumb}
          <span class="text-muted-foreground" aria-hidden="true">/</span>
          {#if crumb.href}
            <a class="text-muted-foreground no-underline hover:text-foreground" href={crumb.href} onclick={(event) => go(crumb.href!, event)}>{crumb.name}</a>
          {:else}
            <span class="font-semibold" aria-current="page">{crumb.name}</span>
          {/if}
        {/each}
      </nav>
    {/if}
    <div class="ml-auto flex gap-1" role="group" aria-label="Theme">
      <Button variant={theme === "light" ? "secondary" : "ghost"} size="sm" aria-pressed={theme === "light"} onclick={() => applyTheme("light")}>Light</Button>
      <Button variant={theme === "dark" ? "secondary" : "ghost"} size="sm" aria-pressed={theme === "dark"} onclick={() => applyTheme("dark")}>Dark</Button>
      <Button variant={theme === "system" ? "secondary" : "ghost"} size="sm" aria-pressed={theme === "system"} onclick={() => applyTheme("system")}>System</Button>
    </div>
  </div>
</header>

<main id="content" class="mx-auto w-[min(72rem,calc(100%-2rem))] pb-16">
  {#if license && !license.allowed}
    <h1 class="mt-8 mb-4 text-xl font-semibold">License</h1>
    <p class="text-sm text-muted-foreground">{license.detail}</p>
  {:else if error}
    <h1 class="mt-8 mb-4 text-xl font-semibold">Instance</h1>
    <p class="text-muted-foreground">{error}</p>
  {:else if missing}
    <h1 class="mt-8 mb-4 text-xl font-semibold">Not found</h1>
    <p class="text-muted-foreground">That page is not on this instance.</p>
  {:else if path.startsWith("/lessorg")}
    <Lessorg {path} {go} />
  {:else if path.startsWith("/website-builder")}
    <Northline {path} {go} />
  {:else if path.startsWith("/trainer")}
    <Trainer />
  {:else if path.startsWith("/grid-synth")}
    <GridSynth {path} {go} />
  {:else if path === "/" && overview}
    <h1 class="mt-8 mb-2 text-xl font-semibold">Instance</h1>
    <p class="mb-6 text-sm text-muted-foreground">{statusLine(overview.host)}</p>
    <div class="grid gap-3">
      <a class="block no-underline" href="/apps" onclick={(event) => go("/apps", event)}>
        <Card.Root>
          <Card.Header>
            <Card.Title>Apps</Card.Title>
            <Card.Description>{overview.running} of {overview.known} running</Card.Description>
          </Card.Header>
        </Card.Root>
      </a>
      <a class="block no-underline" href="/storage" onclick={(event) => go("/storage", event)}>
        <Card.Root>
          <Card.Header>
            <Card.Title>Storage</Card.Title>
            <Card.Description>{overview.mounts} {overview.mounts === 1 ? "mount" : "mounts"}{overview.host.disk ? ` · ${overview.host.disk_mount} ${overview.host.disk_pct}%` : ""}</Card.Description>
          </Card.Header>
        </Card.Root>
      </a>
      <a class="block no-underline" href="/network" onclick={(event) => go("/network", event)}>
        <Card.Root>
          <Card.Header>
            <Card.Title>Network</Card.Title>
            <Card.Description>{overview.interfaces} {overview.interfaces === 1 ? "interface" : "interfaces"}</Card.Description>
          </Card.Header>
        </Card.Root>
      </a>
    </div>
  {:else if path === "/apps"}
    <h1 class="mt-8 mb-4 text-xl font-semibold">Apps</h1>
    {#if apps.length}
      <Table.Root>
        <Table.Header>
          <Table.Row>
            <Table.Head>Name</Table.Head>
            <Table.Head>State</Table.Head>
            <Table.Head>Address</Table.Head>
          </Table.Row>
        </Table.Header>
        <Table.Body>
          {#each apps as item}
            <Table.Row>
              <Table.Cell><a href={item.url.startsWith("/") ? item.url : `/apps/${item.id}`} onclick={(event) => go(item.url.startsWith("/") ? item.url : `/apps/${item.id}`, event)}>{item.name}</a></Table.Cell>
              <Table.Cell>{item.state}</Table.Cell>
              <Table.Cell class="text-muted-foreground">{item.url}</Table.Cell>
            </Table.Row>
          {/each}
        </Table.Body>
      </Table.Root>
    {:else}
      <p class="text-muted-foreground">No apps are listed.</p>
    {/if}
  {:else if app}
    <h1 class="mt-8 mb-4 text-xl font-semibold">{app.name}</h1>
    <p class="text-sm"><a class="underline underline-offset-2" href={app.url} onclick={(event) => go(app!.url, event)}>Open {app.name}</a></p>
  {:else if path === "/storage"}
    <h1 class="mt-8 mb-2 text-xl font-semibold">Storage</h1>
    <p class="mb-6 max-w-[66ch] text-sm text-muted-foreground">Mounted filesystems on this machine. Kernel and container runtime mounts are left out.</p>
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>Mount</Table.Head>
          <Table.Head>Type</Table.Head>
          <Table.Head>Used</Table.Head>
          <Table.Head>Size</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each mounts as mount}
          <Table.Row>
            <Table.Cell>{mount.path}</Table.Cell>
            <Table.Cell>{mount.fstype}</Table.Cell>
            <Table.Cell>{mount.used} · {mount.used_pct}%</Table.Cell>
            <Table.Cell>{mount.size}</Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  {:else if path === "/network"}
    <h1 class="mt-8 mb-2 text-xl font-semibold">Network</h1>
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>Interface</Table.Head>
          <Table.Head>State</Table.Head>
          <Table.Head>Addresses</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each interfaces as iface}
          <Table.Row>
            <Table.Cell>{iface.name}</Table.Cell>
            <Table.Cell>{iface.state}</Table.Cell>
            <Table.Cell class="text-muted-foreground">{iface.addresses}</Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  {/if}
</main>
