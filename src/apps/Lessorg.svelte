<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import type { Heading, Outline } from "$lib/apps";
  import { setAppCommand, setAppKeys, typingTarget, type Mode } from "$lib/keys";

  let { path, go }: { path: string; go: (href: string, event?: MouseEvent) => void } = $props();

  let outline = $state<Outline | null>(null);
  let heading = $state<Heading | null>(null);
  let source = $state("");
  let draft = $state("* ");
  let query = $state("");
  let open = $state<Record<string, boolean>>({});
  let selected = $state("");
  let error = $state("");

  const zoomId = $derived(path.startsWith("/lessorg/z/") ? path.slice("/lessorg/z/".length) : "");
  const readId = $derived(path.startsWith("/lessorg/read/") ? path.slice("/lessorg/read/".length) : "");
  const editId = $derived(path.startsWith("/lessorg/edit/") ? path.slice("/lessorg/edit/".length) : "");

  function find(nodes: Heading[], id: string): Heading | null {
    for (const node of nodes) {
      if (node.id === id) return node;
      const child = find(node.children, id);
      if (child) return child;
    }
    return null;
  }

  function parentOf(nodes: Heading[], id: string, parent: Heading | null = null): Heading | null {
    for (const node of nodes) {
      if (node.id === id) return parent;
      const found = parentOf(node.children, id, node);
      if (found || node.children.some((child) => child.id === id)) return found ?? node;
    }
    return null;
  }

  function tagged(nodes: Heading[], tag: string): Heading[] {
    const rows: Heading[] = [];
    const walk = (list: Heading[]) => {
      for (const node of list) {
        if (node.tags.includes(tag)) rows.push(node);
        walk(node.children);
      }
    };
    walk(nodes);
    return rows;
  }

  function matches(node: Heading, q: string): boolean {
    if (!q) return true;
    const hay = `${node.title} ${node.body} ${node.tags.join(" ")}`.toLowerCase();
    return hay.includes(q) || node.children.some((child) => matches(child, q));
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

  const place = $derived.by(() => {
    if (!outline || !selected) return [];
    const trail: Heading[] = [];
    let id = selected;
    while (id) {
      const node = find(outline.roots, id);
      if (!node) break;
      trail.unshift(node);
      id = parentOf(outline.roots, id)?.id ?? "";
    }
    return trail;
  });

  async function load() {
    error = "";
    const response = await fetch("/api/lessorg");
    if (!response.ok) {
      error = response.status === 503 ? "lessorg is stopped." : "The outline could not be read.";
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
      selected = id;
    } else {
      heading = null;
      if (!selected && flat[0]) selected = flat[0].id;
    }
  }

  function toggle(id: string) {
    const node = outline ? find(outline.roots, id) : null;
    const current = open[id] ?? ((node?.level ?? 1) <= 2);
    open = { ...open, [id]: !current };
  }

  function move(delta: number) {
    const index = Math.max(0, flat.findIndex((node) => node.id === selected));
    selected = flat[Math.max(0, Math.min(flat.length - 1, index + delta))]?.id ?? selected;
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

  function onKey(event: KeyboardEvent, mode: Mode): boolean {
    if (typingTarget(event.target)) {
      if (event.key === "Escape") {
        (event.target as HTMLElement).blur();
        return true;
      }
      return false;
    }
    if (mode !== "normal") return false;
    if (event.key === ":") return false;
    if (readId || editId) {
      if (event.key === "e" && heading) {
        event.preventDefault();
        go(`/lessorg/edit/${heading.id}`);
        return true;
      }
      if (event.key === "u" || event.key === "h") {
        event.preventDefault();
        go(heading ? `/lessorg/z/${heading.id}` : "/lessorg");
        return true;
      }
      return false;
    }
    if (path !== "/lessorg" && !path.startsWith("/lessorg/z/")) return false;
    if (event.key === "j") {
      event.preventDefault();
      move(1);
      return true;
    }
    if (event.key === "k") {
      event.preventDefault();
      move(-1);
      return true;
    }
    if (event.key === "l" && selected) {
      event.preventDefault();
      const node = flat.find((item) => item.id === selected);
      const expanded = open[selected] ?? ((node?.level ?? 1) <= 2);
      if (node?.children.length && !expanded) toggle(selected);
      else if (node?.children[0]) selected = node.children[0].id;
      else go(`/lessorg/z/${selected}`);
      return true;
    }
    if (event.key === "h" && selected) {
      event.preventDefault();
      const node = outline ? find(outline.roots, selected) : null;
      const expanded = open[selected] ?? ((node?.level ?? 1) <= 2);
      if (node?.children.length && expanded) open = { ...open, [selected]: false };
      else {
        const parent = outline ? parentOf(outline.roots, selected) : null;
        if (parent) selected = parent.id;
        else if (zoomId) go("/lessorg");
      }
      return true;
    }
    if (event.key === "Enter" && selected) {
      event.preventDefault();
      go(`/lessorg/read/${selected}`);
      return true;
    }
    if (event.key === "Tab" && selected) {
      event.preventDefault();
      go(`/lessorg/z/${selected}`);
      return true;
    }
    if (event.key === "o") {
      event.preventDefault();
      go("/lessorg/new");
      return true;
    }
    if (event.key === "t") {
      event.preventDefault();
      go("/lessorg/tags");
      return true;
    }
    if (event.key === "/") {
      event.preventDefault();
      document.getElementById("outline-filter")?.focus();
      return true;
    }
    return false;
  }

  function onCommand(line: string): string | void {
    const [cmd] = line.split(/\s+/);
    if ((cmd === "w" || cmd === "write") && editId) {
      void save();
      return "written";
    }
    if (cmd === "e" && (heading || selected)) {
      go(`/lessorg/edit/${heading?.id || selected}`);
      return "";
    }
    if (cmd === "o" || cmd === "new") {
      go("/lessorg/new");
      return "";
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
{:else if path === "/lessorg/tags" && outline}
  <h1 class="mt-2 mb-3 text-xl font-semibold">Tags</h1>
  {#each outline.tags as tag}
    <button class="nav-row" data-nav type="button" onclick={() => go(`/lessorg/tags/${tag.name}`)}><span>{tag.name}</span><span class="text-muted-foreground">{tag.count}</span></button>
  {/each}
{:else if path.startsWith("/lessorg/tags/") && outline}
  {@const tag = path.slice("/lessorg/tags/".length)}
  <h1 class="mt-2 mb-3 text-xl font-semibold">{tag}</h1>
  {#each tagged(outline.roots, tag) as node}
    <button class="nav-row" data-nav type="button" onclick={() => go(`/lessorg/read/${node.id}`)}><span>{node.title}</span><span class="text-muted-foreground">{node.tags.join(" ")}</span></button>
  {/each}
{:else if path === "/lessorg/new"}
  <h1 class="mt-2 mb-3 text-xl font-semibold">Write</h1>
  <form class="grid gap-3" onsubmit={(event) => { event.preventDefault(); void create(); }}>
    <textarea class="min-h-48 border bg-transparent p-2 font-mono text-sm" bind:value={draft} aria-label="Org heading"></textarea>
    <div><button class="border px-2 py-1 text-sm" type="submit">Add</button></div>
  </form>
{:else if editId && heading}
  <h1 class="mt-2 mb-3 text-xl font-semibold">{heading.title}</h1>
  <form class="grid gap-3" onsubmit={(event) => { event.preventDefault(); void save(); }}>
    <textarea class="min-h-72 border bg-transparent p-2 font-mono text-sm" bind:value={source} aria-label="Org source"></textarea>
    <div class="flex gap-3 text-sm">
      <button class="border px-2 py-1" type="submit">Save</button>
      <button class="underline" type="button" onclick={() => go(`/lessorg/read/${editId}`)}>Cancel</button>
    </div>
  </form>
{:else if readId && heading}
  <article class="mt-2">
    <p class="text-sm text-muted-foreground">{heading.tags.join(" ")}</p>
    <h1 class="mt-1 text-xl font-semibold">{heading.todo ? `${heading.todo} ` : ""}{heading.title}</h1>
    <div class="mt-4 max-w-[66ch] whitespace-pre-wrap leading-relaxed">{heading.body}</div>
    <p class="mt-4 text-sm"><button class="underline" type="button" onclick={() => go(`/lessorg/edit/${heading!.id}`)}>Edit</button> · <button class="underline" type="button" onclick={() => go(`/lessorg/z/${heading!.id}`)}>Zoom</button></p>
  </article>
{:else if outline}
  <div class="mt-2 mb-3 flex items-baseline justify-between gap-3">
    <h1 class="text-xl font-semibold">{zoomId ? (find(outline.roots, zoomId)?.title ?? "lessorg") : "lessorg"}</h1>
    <p class="text-sm text-muted-foreground">j/k · h/l · Enter read · Tab zoom · o write · / filter</p>
  </div>
  <input id="outline-filter" data-filter class="mb-4 w-full border bg-transparent px-2 py-1 text-sm" bind:value={query} placeholder="Filter" />
  <div class="grid gap-6 md:grid-cols-[14rem_1fr]">
    <ol class="text-sm">
      {#each place as node, index}
        <li style={`padding-left:${index * 0.75}rem`}>
          <button class="underline" type="button" onclick={() => go(`/lessorg/z/${node.id}`)}>{node.title}</button>
        </li>
      {/each}
    </ol>
    <ol class="grid gap-0.5 text-sm">
      {#each flat as node}
        {@const expanded = open[node.id] ?? node.level <= 2}
        <li>
          <button
            class="nav-row"
            data-nav
            type="button"
            aria-current={node.id === selected ? "true" : undefined}
            style={`padding-left:${(node.level - (visibleRoots[0]?.level ?? 1)) * 1.1}rem`}
            onclick={() => { selected = node.id; go(`/lessorg/read/${node.id}`); }}
          >
            <span>{node.children.length ? (expanded || query ? "− " : "+ ") : ""}{node.todo ? `${node.todo} ` : ""}{node.title}</span>
            <span class="text-muted-foreground">{node.tags.join(" ")}</span>
          </button>
        </li>
      {/each}
    </ol>
  </div>
{/if}
