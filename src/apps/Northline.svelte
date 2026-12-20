<script lang="ts">
  import { Button } from "$lib/components/ui/button/index.js";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Textarea } from "$lib/components/ui/textarea/index.js";
  import * as Table from "$lib/components/ui/table/index.js";
  import type { Site } from "$lib/apps";

  let { path, go }: { path: string; go: (href: string, event?: MouseEvent) => void } = $props();

  let sites = $state<Site[]>([]);
  let site = $state<Site | null>(null);
  let name = $state("");
  let client = $state("");
  let email = $state("");
  let error = $state("");
  let status = $state("");

  const siteId = $derived(path.startsWith("/website-builder/") ? path.slice("/website-builder/".length).split("/")[0] : "");

  async function load() {
    error = "";
    status = "";
    if (siteId) {
      const response = await fetch(`/api/sites/${siteId}`);
      if (!response.ok) {
        error = "That site is not on this desk.";
        site = null;
        return;
      }
      site = await response.json();
      return;
    }
    const response = await fetch("/api/sites");
    if (!response.ok) {
      error = "The desk could not be read.";
      return;
    }
    sites = await response.json();
    site = null;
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
    status = "Saved";
  }

  $effect(() => {
    path;
    void load();
  });
</script>

{#if error}
  <p class="mt-8 text-sm text-muted-foreground">{error}</p>
{:else if site}
  <div class="mt-8 mb-4 flex items-baseline justify-between gap-3">
    <h1 class="text-xl font-semibold">{site.name}</h1>
    <a class="text-sm underline underline-offset-2" href={`/preview/${site.id}/`} target="_blank" rel="noreferrer">Preview</a>
  </div>
  <form class="grid gap-3" onsubmit={(event) => { event.preventDefault(); void save(); }}>
    <label class="grid gap-1 text-sm">Name <Input bind:value={site.name} /></label>
    <label class="grid gap-1 text-sm">Tagline <Input bind:value={site.tagline} /></label>
    <label class="grid gap-1 text-sm">Email <Input bind:value={site.email} /></label>
    <label class="grid gap-1 text-sm">Phone <Input bind:value={site.phone} /></label>
    <label class="grid gap-1 text-sm">Home <Textarea bind:value={site.home} /></label>
    <label class="grid gap-1 text-sm">Services <Textarea bind:value={site.services} /></label>
    <label class="grid gap-1 text-sm">About <Textarea bind:value={site.about} /></label>
    <label class="grid gap-1 text-sm">Contact <Textarea bind:value={site.contact} /></label>
    <div><Button type="submit">Save</Button></div>
  </form>
  {#if status}<p class="mt-3 text-sm text-muted-foreground">{status}</p>{/if}
{:else}
  <h1 class="mt-8 mb-2 text-xl font-semibold">Northline</h1>
  <p class="mb-6 max-w-[66ch] text-sm text-muted-foreground">Sites for local businesses. Each site keeps its pages and a preview.</p>
  <form class="mb-8 grid gap-2 sm:grid-cols-[1fr_1fr_1fr_auto]" onsubmit={(event) => { event.preventDefault(); void create(); }}>
    <Input bind:value={name} placeholder="Site name" aria-label="Site name" />
    <Input bind:value={client} placeholder="Client" aria-label="Client" />
    <Input bind:value={email} placeholder="Email" aria-label="Email" />
    <Button type="submit">Add site</Button>
  </form>
  {#if sites.length}
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>Site</Table.Head>
          <Table.Head>Client</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each sites as item}
          <Table.Row>
            <Table.Cell><a href={`/website-builder/${item.id}`} onclick={(event) => go(`/website-builder/${item.id}`, event)}>{item.name}</a></Table.Cell>
            <Table.Cell class="text-muted-foreground">{item.client || item.email}</Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  {:else}
    <p class="text-sm text-muted-foreground">No sites yet.</p>
  {/if}
{/if}
