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
  let previewOpen = $state(true);
  let previewTick = $state(0);

  const siteId = $derived(path.startsWith("/website-builder/") ? path.slice("/website-builder/".length).split("/")[0] : "");
  const view = $derived(
    path.endsWith("/source") ? "source" : path.endsWith("/ops") ? "ops" : siteId ? "content" : "desk",
  );
  const previewSrc = $derived(site?.built ? `/preview/${site.id}/?t=${previewTick}` : "");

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
    if (!site) return "Open a site first.";
    const response = await fetch(`/api/sites/${site.id}`, {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(site),
    });
    if (!response.ok) {
      error = await response.text();
      return error || "The save failed.";
    }
    site = await response.json();
    previewTick = Date.now();
    status = "saved";
    return "written";
  }

  async function saveFile() {
    if (!siteId) return "Open a site first.";
    const response = await fetch(`/api/sites/${siteId}/file`, {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ path: file, body }),
    });
    if (!response.ok) {
      error = await response.text();
      return error || "The save failed.";
    }
    site = await response.json();
    status = `saved ${file}`;
    return "written";
  }

  async function build() {
    if (!siteId) return "Open a site first.";
    if (view === "source") {
      const written = await saveFile();
      if (written !== "written") return written;
    } else if (site) {
      const saved = await save();
      if (saved !== "written") return saved;
    }
    const response = await fetch(`/api/sites/${siteId}/build`, { method: "POST" });
    if (!response.ok) {
      const detail = await response.text();
      error = detail || "The build failed.";
      status = error;
      return error;
    }
    site = await response.json();
    previewOpen = true;
    previewTick = Date.now();
    status = "built";
    error = "";
    return "built";
  }

  function preview(arg = "") {
    if (!siteId) return "Open a site first.";
    if (!site?.built) return "Build the site first.";
    if (arg === "open") {
      window.open(`/preview/${siteId}/`, "_blank");
      return "preview";
    }
    if (arg === "hide") {
      previewOpen = false;
      return "preview hidden";
    }
    if (arg === "show" || arg === "reload" || !previewOpen) {
      previewOpen = true;
      previewTick = Date.now();
      return "preview";
    }
    previewOpen = false;
    return "preview hidden";
  }

  function fieldValue(field: string) {
    if (!site) return "";
    const map: Record<string, string> = {
      title: site.name,
      name: site.name,
      tagline: site.tagline,
      home: site.home,
      intro: site.home,
      about: site.about,
      services: site.services,
      contact: site.contact,
      email: site.email,
      phone: site.phone,
      location: site.location,
      address: site.location,
      mode: site.theme_mode,
      theme: site.theme_mode,
      primary: site.primary,
      font: site.font,
      spacing: site.spacing,
      align: site.align,
    };
    return map[field] ?? "";
  }

  function applyField(field: string, value: string) {
    if (!site) return false;
    if (field === "title" || field === "name") site.name = value;
    else if (field === "tagline") site.tagline = value;
    else if (field === "home" || field === "intro") site.home = value;
    else if (field === "about") site.about = value;
    else if (field === "services") site.services = value;
    else if (field === "contact") site.contact = value;
    else if (field === "email") site.email = value;
    else if (field === "phone") site.phone = value;
    else if (field === "location" || field === "address") site.location = value;
    else if (field === "mode" || field === "theme") site.theme_mode = value;
    else if (field === "primary") site.primary = value;
    else if (field === "font") site.font = value;
    else if (field === "spacing") site.spacing = value;
    else if (field === "align") site.align = value;
    else return false;
    return true;
  }

  const fieldNames = [
    "title",
    "tagline",
    "home",
    "about",
    "services",
    "contact",
    "email",
    "phone",
    "location",
    "mode",
    "primary",
    "font",
    "spacing",
    "align",
  ];

  async function runCommand(line: string): Promise<string | void> {
    const [cmd, ...rest] = line.split(/\s+/);
    const arg = rest.join(" ");
    if (cmd === "w" || cmd === "write") {
      if (!siteId) return "Open a site first.";
      if (view === "source") return saveFile();
      return save();
    }
    if (cmd === "b" || cmd === "build") return build();
    if (cmd === "p" || cmd === "preview") return preview(arg);
    if ((cmd === "source" || cmd === "content" || cmd === "ops") && siteId) {
      go(cmd === "content" ? `/website-builder/${siteId}` : `/website-builder/${siteId}/${cmd}`);
      return "";
    }
    if (cmd === "1" && siteId) {
      go(`/website-builder/${siteId}/source`);
      return "";
    }
    if (cmd === "2" && siteId) {
      go(`/website-builder/${siteId}`);
      return "";
    }
    if (cmd === "3" && siteId) {
      go(`/website-builder/${siteId}/ops`);
      return "";
    }
    if (cmd === "desk" || cmd === "sites" || cmd === "q") {
      go("/website-builder");
      return "";
    }
    if ((cmd === "e" || cmd === "edit") && arg && siteId) {
      go(`/website-builder/${siteId}/source`);
      await openFile(arg);
      return arg;
    }
    if (cmd === "new") {
      go("/website-builder");
      queueMicrotask(() => document.getElementById("site-name")?.focus());
      return "Name the site.";
    }
    if (cmd === "fields" || cmd === "settings") {
      if (!siteId) return "Open a site first.";
      return fieldNames.join(" ");
    }
    if (cmd === "get") {
      if (!siteId) return "Open a site first.";
      if (!arg) return "usage: get field";
      if (!fieldNames.includes(arg) && !["name", "intro", "address", "theme"].includes(arg)) {
        return `Unknown field: ${arg}`;
      }
      return fieldValue(arg) || "(empty)";
    }
    if (cmd === "set") {
      if (!site) return "Open a site first.";
      const [field, ...value] = rest;
      if (!field) return "usage: set field value";
      if (!applyField(field, value.join(" "))) return `Unknown field: ${field}`;
      const saved = await save();
      if (saved !== "written") return saved;
      return `${field} set`;
    }
    return undefined;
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
    const aliases: Record<string, string> = {
      "1": "source",
      "2": "content",
      "3": "ops",
      p: "preview",
      b: "build",
    };
    if (aliases[event.key]) {
      event.preventDefault();
      void runCommand(aliases[event.key]).then((message) => {
        if (message) status = message;
      });
      return true;
    }
    if (event.key === "i") {
      event.preventDefault();
      document.querySelector<HTMLElement>("textarea, input")?.focus();
      return true;
    }
    return false;
  }

  function onCommand(line: string): string | void | Promise<string | void> {
    return runCommand(line);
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

{#snippet previewPane()}
  <aside class="northline-preview" aria-label="Preview">
    <p class="northline-preview-head">preview</p>
    {#if site?.built && previewOpen}
      <iframe class="northline-preview-frame" title="Site preview" src={previewSrc}></iframe>
    {:else if site?.built}
      <p class="text-sm text-muted-foreground">Preview hidden. Press p or :preview to show it.</p>
    {:else}
      <p class="text-sm text-muted-foreground">Build the site first. :build</p>
    {/if}
    {#if site?.built}
      <p class="text-sm"><a href={`/preview/${site.id}/`} target="_blank" rel="noreferrer">Open preview</a></p>
    {/if}
  </aside>
{/snippet}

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
  <div class="northline-site">
    <div class="grid gap-4 md:grid-cols-[12rem_1fr]">
      <ol class="text-sm">
        {#each files as item (item)}
          <li><button class="nav-row" data-nav type="button" aria-current={item === file ? "true" : undefined} onclick={() => void openFile(item)}>{item}</button></li>
        {/each}
      </ol>
      <form class="grid gap-2" onsubmit={(event) => { event.preventDefault(); void saveFile(); }}>
        <textarea class="min-h-80 border bg-transparent p-2 font-mono text-sm" bind:value={body} aria-label={file}></textarea>
        <div><button class="border px-2 py-1 text-sm" type="submit">Save</button></div>
      </form>
    </div>
    {@render previewPane()}
  </div>
  {#if status}<p class="mt-2 text-sm text-muted-foreground">{status}</p>{/if}
{:else if site && view === "ops"}
  <h1 class="mt-2 mb-3 text-xl font-semibold">{site.name}</h1>
  <div class="northline-site">
    <div>
      <p class="text-sm text-muted-foreground">Build writes the Hugo preview from the site source. Preview shows that build.</p>
      <p class="mt-3 text-sm"><button class="underline" data-nav type="button" onclick={() => void build()}>Build</button> · <a href={`/preview/${site.id}/`} target="_blank" rel="noreferrer">Preview</a></p>
      {#if status}<p class="mt-2 text-sm">{status}</p>{/if}
    </div>
    {@render previewPane()}
  </div>
{:else if site}
  <div class="mt-2 mb-3 flex items-baseline justify-between gap-3">
    <h1 class="text-xl font-semibold">{site.name}</h1>
  </div>
  <div class="northline-site">
    <form class="grid max-w-2xl gap-3 text-sm" onsubmit={(event) => { event.preventDefault(); void save(); }}>
      <label>Name <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.name} /></label>
      <label>Tagline <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.tagline} /></label>
      <label>Email <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.email} /></label>
      <label>Phone <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.phone} /></label>
      <label>Location <input class="mt-1 w-full border bg-transparent px-2 py-1" bind:value={site.location} /></label>
      <label>Home <textarea class="mt-1 min-h-24 w-full border bg-transparent px-2 py-1" bind:value={site.home}></textarea></label>
      <label>Services <textarea class="mt-1 min-h-24 w-full border bg-transparent px-2 py-1" bind:value={site.services}></textarea></label>
      <label>About <textarea class="mt-1 min-h-24 w-full border bg-transparent px-2 py-1" bind:value={site.about}></textarea></label>
      <label>Contact <textarea class="mt-1 min-h-20 w-full border bg-transparent px-2 py-1" bind:value={site.contact}></textarea></label>
      <div><button class="border px-2 py-1" type="submit">Save</button></div>
    </form>
    {@render previewPane()}
  </div>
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
  {#each sites as item, index (item.id)}
    <button class="nav-row" data-nav type="button" aria-current={index === selected ? "true" : undefined} onclick={() => go(`/website-builder/${item.id}`)}>
      <span>{item.name}</span><span class="text-muted-foreground">{item.client || item.email}</span>
    </button>
  {:else}
    <p class="text-sm text-muted-foreground">No sites yet.</p>
  {/each}
{/if}
