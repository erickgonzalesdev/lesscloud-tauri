<script lang="ts">
  import { onMount } from "svelte";
  import { api, statusLine, type AppStatus, type License, type Mount, type NetInterface, type Overview } from "./lib/api";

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

  const crumbs = $derived(crumbsFor(path, app?.name));
  const title = $derived(titleFor(path, app?.name, missing));

  function crumbsFor(current: string, appName?: string): Crumb[] {
    if (current === "/") return [];
    if (current === "/apps") return [{ name: "Apps" }];
    if (current.startsWith("/apps/")) {
      return [{ name: "Apps", href: "/apps" }, { name: appName || current.slice(6) }];
    }
    if (current === "/storage") return [{ name: "Storage" }];
    if (current === "/network") return [{ name: "Network" }];
    return [{ name: "Not found" }];
  }

  function titleFor(current: string, appName: string | undefined, notFound: boolean): string {
    if (notFound) return "Not found";
    if (current === "/") return "Instance";
    if (current === "/apps") return "Apps";
    if (current.startsWith("/apps/")) return appName || "App";
    if (current === "/storage") return "Storage";
    if (current === "/network") return "Network";
    return "Not found";
  }

  function applyTheme(next: Theme) {
    theme = next;
    localStorage.setItem("theme", next);
    if (next === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = next;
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
    const onPop = () => {
      path = location.pathname;
      void load();
    };
    window.addEventListener("popstate", onPop);
    void load();
    const timer = window.setInterval(() => {
      if (path === "/" || path === "/apps" || path.startsWith("/apps/")) void load();
    }, 8000);
    return () => {
      window.removeEventListener("popstate", onPop);
      window.clearInterval(timer);
    };
  });
</script>

<a class="skip" href="#content">Skip to content</a>
<header class="site">
  <div class="wrap bar">
    <a class="wordmark" href="/" aria-current={path === "/" ? "page" : undefined} onclick={(event) => go("/", event)}>lesscloud</a>
    {#if crumbs.length}
      <nav class="path" aria-label="Where you are">
        {#each crumbs as crumb}
          <span class="sep" aria-hidden="true">/</span>
          {#if crumb.href}
            <a href={crumb.href} onclick={(event) => go(crumb.href!, event)}>{crumb.name}</a>
          {:else}
            <span aria-current="page">{crumb.name}</span>
          {/if}
        {/each}
      </nav>
    {/if}
    <div class="tools theme">
      <div class="theme-set" role="group" aria-label="Theme">
        <button type="button" aria-pressed={theme === "light"} onclick={() => applyTheme("light")}>Light</button>
        <button type="button" aria-pressed={theme === "dark"} onclick={() => applyTheme("dark")}>Dark</button>
        <button type="button" aria-pressed={theme === "system"} onclick={() => applyTheme("system")}>System</button>
      </div>
    </div>
  </div>
</header>

<main id="content" class="wrap">
  {#if license && !license.allowed}
    <h1>License</h1>
    <p class="lead">{license.detail}</p>
  {:else if error}
    <h1>Instance</h1>
    <p class="empty">{error}</p>
  {:else if missing}
    <h1>Not found</h1>
    <p class="empty">That page is not on this instance.</p>
  {:else if path === "/" && overview}
    <h1>Instance</h1>
    <p class="meta">{statusLine(overview.host)}</p>
    <ul class="index">
      <li>
        <a href="/apps" onclick={(event) => go("/apps", event)}>Apps</a>
        <span class="meta">{overview.running} of {overview.known} running</span>
      </li>
      <li>
        <a href="/storage" onclick={(event) => go("/storage", event)}>Storage</a>
        <span class="meta">{overview.mounts} {overview.mounts === 1 ? "mount" : "mounts"}{overview.host.disk ? ` · ${overview.host.disk_mount} ${overview.host.disk_pct}%` : ""}</span>
      </li>
      <li>
        <a href="/network" onclick={(event) => go("/network", event)}>Network</a>
        <span class="meta">{overview.interfaces} {overview.interfaces === 1 ? "interface" : "interfaces"}</span>
      </li>
    </ul>
  {:else if path === "/apps"}
    <h1>Apps</h1>
    {#if apps.length}
      <table>
        <thead>
          <tr><th>Name</th><th>State</th><th>Address</th></tr>
        </thead>
        <tbody>
          {#each apps as item}
            <tr>
              <td><a href={`/apps/${item.id}`} onclick={(event) => go(`/apps/${item.id}`, event)}>{item.name}</a></td>
              <td>{item.state}</td>
              <td class="meta">{item.url}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="empty">No apps are listed.</p>
    {/if}
  {:else if app}
    <h1>{app.name}</h1>
    <dl class="facts">
      <dt>State</dt>
      <dd>{app.state}{app.detail ? ` · ${app.detail}` : ""}</dd>
      <dt>Address</dt>
      <dd><a href={app.url}>{app.url}</a></dd>
      <dt>Health</dt>
      <dd>{app.check}</dd>
    </dl>
  {:else if path === "/storage"}
    <h1>Storage</h1>
    <p class="lead">Mounted filesystems on this machine. Kernel and container runtime mounts are left out.</p>
    {#if mounts.length}
      <table>
        <thead>
          <tr><th>Mount</th><th>Type</th><th>Used</th><th>Size</th></tr>
        </thead>
        <tbody>
          {#each mounts as mount}
            <tr>
              <td>{mount.path}</td>
              <td>{mount.fstype}</td>
              <td>{mount.used} · {mount.used_pct}%</td>
              <td>{mount.size}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="empty">No mounts could be read.</p>
    {/if}
  {:else if path === "/network"}
    <h1>Network</h1>
    <p class="lead">Interfaces on this machine.</p>
    {#if interfaces.length}
      <table>
        <thead>
          <tr><th>Interface</th><th>State</th><th>Addresses</th></tr>
        </thead>
        <tbody>
          {#each interfaces as iface}
            <tr>
              <td>{iface.name}</td>
              <td>{iface.state}</td>
              <td class="meta">{iface.addresses}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="empty">No interfaces could be read.</p>
    {/if}
  {/if}
</main>
