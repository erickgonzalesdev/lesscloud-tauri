<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import type { Site } from "$lib/apps";
  import { setAppCommand, setAppKeys, typingTarget, type Mode } from "$lib/keys";

  let { path, go }: { path: string; go: (href: string, event?: MouseEvent) => void } = $props();

  let sites = $state<Site[]>([]);
  let site = $state<Site | null>(null);
  let files = $state<string[]>([]);
  let file = $state("hugo.toml");
  let body = $state("");
  let name = $state("");
  let client = $state("");
  let email = $state("");
  let selected = $state(0);
  let error = $state("");
  let status = $state("");

  const siteId = $derived(path.startsWith("/website-builder/") ? path.slice("/website-builder/".length).split("/")[0] : "");
  const view = $derived(
    path.endsWith("/source") ? "source" : path.endsWith("/ops") ? "ops" : siteId ? "content" : "desk",
  );

  async function load() {
    error = "";
    status = "";
    if (siteId) {
      const response = await fetch(`/api/sites/${siteId}`);
      if (!response.ok) {
        error = response.status === 503 ? "Northline is stopped." : "That site is not on this desk.";
        site = null;
        return;
      }
      site = await response.json();
      const listed = await fetch(`/api/sites/${siteId}/files`);
      files = listed.ok ? await listed.json() : [];
      if (view === "source") await openFile(file || files[0] || "hugo.toml");
      return;
    }
    const response = await fetch("/api/sites");
    if (!response.ok) {
      error = response.status === 503 ? "Northline is stopped." : "The desk could not be read.";
      return;
    }
    sites = await response.json();
    site = null;
  }

  async function openFile(next: string) {
    file = next;
    const response = await fetch(`/api/sites/${siteId}/file?path=${encodeURIComponent(next)}`);
    if (!response.ok) {
      error = "That file could not be read.";
      return;
    }
    const payload = await response.json();
    body = payload.body ?? "";
  }

  async function create() {
    const response = await fetch("/api/sites", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ name, client, email }),
    });
    if (!response.ok) {
      error = await response.text();
      return;
    }
    const created = await response.json();
    name = "";
    client = "";
    email = "";
    go(`/website-builder/${created.id}`);
  }

  async function save() {
    if (!site) return;
    const response = await fetch(`/api/sites/${site.id}`, {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(site),
    });
    if (!response.ok) {
      error = await response.text();
      return;
    }
    site = await response.json();
    status = "saved";
  }

  async function saveFile() {
    const response = await fetch(`/api/sites/${siteId}/file`, {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ path: file, body }),
    });
    if (!response.ok) {
      error = await response.text();
      return;
    }
    site = await response.json();
    status = `saved ${file}`;
  }

  function onKey(event: KeyboardEvent, mode: Mode): boolean {
    if (typingTarget(event.target)) {
      if (event.key === "Escape") {
        (event.target as HTMLElement).blur();
        return true;
      }
      return false;
    }
    if (mode !== "normal" || event.key === ":") return false;
    if (!siteId) {
      if (event.key === "j") {
        event.preventDefault();
        selected = Math.min(sites.length - 1, selected + 1);
        return true;
      }
      if (event.key === "k") {
        event.preventDefault();
        selected = Math.max(0, selected - 1);
        return true;
      }
      if (event.key === "Enter" && sites[selected]) {
        event.preventDefault();
        go(`/website-builder/${sites[selected].id}`);
        return true;
      }
      if (event.key === "n") {
        event.preventDefault();
        document.getElementById("site-name")?.focus();
        return true;
      }
      return false;
    }
    if (event.key === "1") {
      event.preventDefault();
      go(`/website-builder/${siteId}/source`);
      return true;
    }
    if (event.key === "2") {
      event.preventDefault();
      go(`/website-builder/${siteId}`);
      return true;
    }
    if (event.key === "3") {
      event.preventDefault();
      go(`/website-builder/${siteId}/ops`);
      return true;
    }
    if (event.key === "p") {
      event.preventDefault();
      window.open(`/preview/${siteId}/`, "_blank");
      return true;
    }
    if (event.key === "b") {
      event.preventDefault();
      void save().then(() => (status = "built"));
      return true;
    }
    if (event.key === "i") {
      event.preventDefault();
      document.querySelector<HTMLElement>("textarea, input")?.focus();
      return true;
    }
    return false;
  }

  function onCommand(line: string): string | void {
    const [cmd, ...rest] = line.split(/\s+/);
    const arg = rest.join(" ");
    if (cmd === "w" || cmd === "write") {
      if (!siteId) return "Open a site first.";
      if (view === "source") void saveFile();
      else void save();
      return "written";
    }
    if (cmd === "b" || cmd === "build") {
      void save().then(() => (status = "built"));
      return "build";
    }
    if (cmd === "p" || cmd === "preview") {
      if (!siteId) return "Open a site first.";
      window.open(`/preview/${siteId}/`, "_blank");
      return "preview";
    }
    if ((cmd === "source" || cmd === "content" || cmd === "ops") && siteId) {
      go(cmd === "content" ? `/website-builder/${siteId}` : `/website-builder/${siteId}/${cmd}`);
      return "";
    }
    if (cmd === "desk" || cmd === "sites" || cmd === "q") {
      go("/website-builder");
      return "";
    }
    if (cmd === "e" && arg && siteId) {
      go(`/website-builder/${siteId}/source`);
      void openFile(arg);
      return arg;
    }
    if (cmd === "new") {
      go("/website-builder");
      queueMicrotask(() => document.getElementById("site-name")?.focus());
      return "Name the site.";
    }
    return undefined;
  }

  onMount(() => {
    setAppKeys(onKey);
    setAppCommand(onCommand);
  });
  onDestroy(() => {
    setAppKeys(null);
    setAppCommand(null);
  });

  $effect(() => {
    path;
    void load();
  });
</script>

{#if error}
  <p class="mt-4 text-sm text-muted-foreground">{error}</p>
{:else if site && view === "source"}
  <div class="mt-2 mb-3 flex flex-wrap items-baseline gap-3">
    <h1 class="text-xl font-semibold">{site.name}</h1>
    <nav class="flex gap-3 text-sm">
      <a href={`/website-builder/${site.id}/source`} onclick={(event) => go(`/website-builder/${site!.id}/source`, event)}>1 source</a>
      <a href={`/website-builder/${site.id}`} onclick={(event) => go(`/website-builder/${site!.id}`, event)}>2 content</a>
      <a href={`/website-builder/${site.id}/ops`} onclick={(event) => go(`/website-builder/${site!.id}/ops`, event)}>3 ops</a>
    </nav>
  </div>
  <div class="grid gap-4 md:grid-cols-[12rem_1fr]">
    <ol class="text-sm">
      {#each files as item}
        <li><button class="nav-row" data-nav type="button" aria-current={item === file ? "true" : undefined} onclick={() => void openFile(item)}>{item}</button></li>
      {/each}
    </ol>
    <form class="grid gap-2" onsubmit={(event) => { event.preventDefault(); void saveFile(); }}>
      <textarea class="min-h-80 border bg-transparent p-2 font-mono text-sm" bind:value={body} aria-label={file}></textarea>
      <div><button class="border px-2 py-1 text-sm" type="submit">Save</button></div>
    </form>
  </div>
  {#if status}<p class="mt-2 text-sm text-muted-foreground">{status}</p>{/if}
{:else if site && view === "ops"}
  <h1 class="mt-2 mb-3 text-xl font-semibold">{site.name}</h1>
  <p class="text-sm text-muted-foreground">Build writes the preview from the site source. Preview opens that build.</p>
  <p class="mt-3 text-sm"><button class="underline" data-nav type="button" onclick={() => void save().then(() => (status = "built"))}>Build</button> · <a href={`/preview/${site.id}/`} target="_blank" rel="noreferrer">Preview</a></p>
  {#if status}<p class="mt-2 text-sm">{status}</p>{/if}
{:else if site}
  <div class="mt-2 mb-3 flex items-baseline justify-between gap-3">
    <h1 class="text-xl font-semibold">{site.name}</h1>
    <a class="text-sm underline" href={`/preview/${site.id}/`} target="_blank" rel="noreferrer">Preview</a>
  </div>
  <form class="grid max-w-2xl gap-3 text-sm" onsubmit={(event) => { event.preventDefault(); void save(); }}>
    <label>Name <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.name} /></label>
    <label>Tagline <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.tagline} /></label>
    <label>Email <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.email} /></label>
    <label>Phone <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.phone} /></label>
    <label>Home <textarea class="mt-1 min-h-24 w-full border bg-transparent px-2 py-1" bind:value={site.home}></textarea></label>
    <label>Services <textarea class="mt-1 min-h-24 w-full border bg-transparent px-2 py-1" bind:value={site.services}></textarea></label>
    <label>About <textarea class="mt-1 min-h-24 w-full border bg-transparent px-2 py-1" bind:value={site.about}></textarea></label>
    <label>Contact <textarea class="mt-1 min-h-20 w-full border bg-transparent px-2 py-1" bind:value={site.contact}></textarea></label>
    <div><button class="border px-2 py-1" type="submit">Save</button></div>
  </form>
  {#if status}<p class="mt-2 text-sm text-muted-foreground">{status}</p>{/if}
{:else}
  <h1 class="mt-2 mb-2 text-xl font-semibold">Northline</h1>
  <p class="mb-4 text-sm text-muted-foreground">Sites. j/k moves, Enter opens, n names a new site, :new also works from the command line.</p>
  <form class="mb-4 grid gap-2 sm:grid-cols-[1fr_1fr_1fr_auto]" onsubmit={(event) => { event.preventDefault(); void create(); }}>
    <input id="site-name" class="border bg-transparent px-2 py-1 text-sm" bind:value={name} placeholder="Site name" aria-label="Site name" />
    <input class="border bg-transparent px-2 py-1 text-sm" bind:value={client} placeholder="Client" aria-label="Client" />
    <input class="border bg-transparent px-2 py-1 text-sm" bind:value={email} placeholder="Email" aria-label="Email" />
    <button class="border px-2 py-1 text-sm" type="submit">Add site</button>
  </form>
  {#each sites as item, index}
    <button class="nav-row" data-nav type="button" aria-current={index === selected ? "true" : undefined} onclick={() => go(`/website-builder/${item.id}`)}>
      <span>{item.name}</span><span class="text-muted-foreground">{item.client || item.email}</span>
    </button>
  {:else}
    <p class="text-sm text-muted-foreground">No sites yet.</p>
  {/each}
{/if}
