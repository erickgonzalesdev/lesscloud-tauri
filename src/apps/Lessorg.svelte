<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { Textarea } from "$lib/components/ui/textarea/index.js";
  import type { Heading, Outline } from "$lib/apps";

  let { path, go }: { path: string; go: (href: string, event?: MouseEvent) => void } = $props();

  let outline = $state<Outline | null>(null);
  let heading = $state<Heading | null>(null);
  let source = $state("");
  let draft = $state("* ");
  let query = $state("");
  let filterOpen = $state(false);
  let open = $state<Record<string, boolean>>({});
  let selected = $state("");
  let error = $state("");
  let status = $state("");

  const zoomId = $derived(path.startsWith("/lessorg/z/") ? path.slice("/lessorg/z/".length) : "");
  const readId = $derived(path.startsWith("/lessorg/read/") ? path.slice("/lessorg/read/".length) : "");
  const editId = $derived(path.startsWith("/lessorg/edit/") ? path.slice("/lessorg/edit/".length) : "");

  function walk(nodes: Heading[], visit: (node: Heading) => void) {
    for (const node of nodes) {
      visit(node);
      walk(node.children, visit);
    }
  }

  function find(nodes: Heading[], id: string): Heading | null {
    for (const node of nodes) {
      if (node.id === id) return node;
      const child = find(node.children, id);
      if (child) return child;
    }
    return null;
  }

  function tagged(nodes: Heading[], tag: string): Heading[] {
    const rows: Heading[] = [];
    walk(nodes, (node) => {
      if (node.tags.includes(tag)) rows.push(node);
    });
    return rows;
  }

  function matches(node: Heading, q: string): boolean {
    if (!q) return true;
    const hay = `${node.title} ${node.body} ${node.tags.join(" ")}`.toLowerCase();
    if (hay.includes(q)) return true;
    return node.children.some((child) => matches(child, q));
  }

  const visibleRoots = $derived.by(() => {
    if (!outline) return [];
    if (zoomId) {
      const node = find(outline.roots, zoomId);
      return node ? [node] : [];
    }
    return outline.roots;
  });

  const flat = $derived.by(() => {
    const rows: Heading[] = [];
    const q = query.trim().toLowerCase();
    const visit = (nodes: Heading[]) => {
      for (const node of nodes) {
        if (!matches(node, q)) continue;
        rows.push(node);
        const expanded = open[node.id] ?? node.level <= 2;
        if (expanded || q) visit(node.children);
      }
    };
    visit(visibleRoots);
    return rows;
  });

  async function load() {
    error = "";
    status = "";
    const response = await fetch("/api/lessorg");
    if (!response.ok) {
      error = "The outline could not be read.";
      return;
    }
    outline = await response.json();
    if (readId || editId) {
      const id = readId || editId;
      const one = await fetch(`/api/lessorg/nodes/${id}`);
      if (!one.ok) {
        error = "That heading is not in the outline.";
        heading = null;
        return;
      }
      heading = await one.json();
      source = heading?.source ?? "";
    } else {
      heading = null;
    }
    if (!selected && flat[0]) selected = flat[0].id;
  }

  function toggle(id: string) {
    const node = outline ? find(outline.roots, id) : null;
    const current = open[id] ?? ((node?.level ?? 1) <= 2);
    open = { ...open, [id]: !current };
  }

  async function save() {
    const response = await fetch(`/api/lessorg/nodes/${editId}`, {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ source }),
    });
    if (!response.ok) {
      error = await response.text();
      return;
    }
    go(`/lessorg/read/${editId}`);
  }

  async function create() {
    const parent = zoomId || "";
    const response = await fetch("/api/lessorg/nodes", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ source: draft, parent }),
    });
    if (!response.ok) {
      error = await response.text();
      return;
    }
    const created = await response.json();
    go(`/lessorg/read/${created.id}`);
  }

  function onKey(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    const typing = target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA");
    if (typing) return;
    if (path !== "/lessorg" && !path.startsWith("/lessorg/z/")) return;
    const index = Math.max(0, flat.findIndex((node) => node.id === selected));
    if (event.key === "j") selected = flat[Math.min(flat.length - 1, index + 1)]?.id ?? selected;
    if (event.key === "k") selected = flat[Math.max(0, index - 1)]?.id ?? selected;
    if (event.key === "l" && selected) toggle(selected);
    if (event.key === "h" && selected) open = { ...open, [selected]: false };
    if (event.key === "Enter" && selected) go(`/lessorg/z/${selected}`);
    if (event.key === "/") {
      event.preventDefault();
      filterOpen = true;
      queueMicrotask(() => document.getElementById("outline-filter")?.focus());
    }
  }

  onMount(() => {
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  $effect(() => {
    path;
    void load();
  });
</script>

{#if error}
  <p class="mt-8 text-sm text-muted-foreground">{error}</p>
{:else if path === "/lessorg/tags" && outline}
  <h1 class="mt-8 mb-4 text-xl font-semibold">Tags</h1>
  <ul class="grid gap-2 text-sm">
    {#each outline.tags as tag}
      <li><a href={`/lessorg/tags/${tag.name}`} onclick={(event) => go(`/lessorg/tags/${tag.name}`, event)}>{tag.name}</a> <span class="text-muted-foreground">{tag.count}</span></li>
    {/each}
  </ul>
{:else if path.startsWith("/lessorg/tags/") && outline}
  {@const tag = path.slice("/lessorg/tags/".length)}
  <h1 class="mt-8 mb-4 text-xl font-semibold">{tag}</h1>
  <ul class="grid gap-2 text-sm">
    {#each tagged(outline.roots, tag) as node}
      <li><a href={`/lessorg/read/${node.id}`} onclick={(event) => go(`/lessorg/read/${node.id}`, event)}>{node.title}</a></li>
    {/each}
  </ul>
{:else if path === "/lessorg/new"}
  <h1 class="mt-8 mb-4 text-xl font-semibold">New heading</h1>
  <form class="grid gap-3" onsubmit={(event) => { event.preventDefault(); void create(); }}>
    <Textarea class="min-h-48 font-mono" bind:value={draft} aria-label="Org heading" />
    <div><Button type="submit">Add</Button></div>
  </form>
{:else if editId && heading}
  <h1 class="mt-8 mb-4 text-xl font-semibold">{heading.title}</h1>
  <form class="grid gap-3" onsubmit={(event) => { event.preventDefault(); void save(); }}>
    <Textarea class="min-h-72 font-mono text-sm" bind:value={source} aria-label="Org source" />
    <div class="flex gap-2">
      <Button type="submit">Save</Button>
      <Button type="button" variant="outline" onclick={() => go(`/lessorg/read/${editId}`)}>Cancel</Button>
    </div>
  </form>
{:else if readId && heading}
  <article class="mt-8">
    <p class="text-sm text-muted-foreground">{heading.tags.join(" ")}</p>
    <h1 class="mt-1 text-xl font-semibold">{heading.todo ? `${heading.todo} ` : ""}{heading.title}</h1>
    <div class="mt-4 max-w-[66ch] whitespace-pre-wrap leading-relaxed">{heading.body}</div>
    <div class="mt-6 flex gap-2">
      <Button variant="outline" onclick={() => go(`/lessorg/edit/${heading!.id}`)}>Edit</Button>
      <Button variant="outline" onclick={() => go(`/lessorg/z/${heading!.id}`)}>Zoom</Button>
    </div>
  </article>
{:else if outline}
  <div class="mt-8 mb-4 flex items-baseline justify-between gap-3">
    <h1 class="text-xl font-semibold">lessorg</h1>
    <div class="flex gap-2">
      <Button size="sm" variant="outline" onclick={() => go("/lessorg/tags")}>Tags</Button>
      <Button size="sm" onclick={() => go("/lessorg/new")}>New</Button>
    </div>
  </div>
  {#if filterOpen}
    <input id="outline-filter" class="mb-4 w-full border bg-transparent px-2 py-1 text-sm" bind:value={query} placeholder="Filter" />
  {/if}
  <ol class="grid gap-1 text-sm">
    {#each flat as node}
      {@const expanded = open[node.id] ?? node.level <= 2}
      <li style={`padding-left: ${(node.level - (visibleRoots[0]?.level ?? 1)) * 1.25}rem`} class={node.id === selected ? "bg-muted" : ""}>
        {#if node.children.length}
          <button class="mr-1 text-muted-foreground" type="button" onclick={() => toggle(node.id)}>{expanded || query ? "−" : "+"}</button>
        {:else}
          <span class="mr-1 inline-block w-3"></span>
        {/if}
        <a href={`/lessorg/read/${node.id}`} onclick={(event) => { selected = node.id; go(`/lessorg/read/${node.id}`, event); }}>{node.todo ? `${node.todo} ` : ""}{node.title}</a>
        {#if node.tags.length}<span class="ml-2 text-muted-foreground">{node.tags.join(" ")}</span>{/if}
        {#if !expanded && node.children.length}<span class="ml-2 text-muted-foreground">{node.children.length}</span>{/if}
      </li>
    {/each}
  </ol>
{/if}
{#if status}<p class="mt-4 text-sm text-muted-foreground">{status}</p>{/if}
