<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { setAppKeys, type Mode } from "$lib/keys";
  import { Button } from "$lib/components/ui/button/index.js";
  import { applyKey, compile, editSteps, editView, hintFor, stepLabel, type EditorId } from "$lib/trainer/drills";
  import { EDITORS, STACKS, clearKey, drillsFor, loadEditorPref, loadStackPref, saveEditorPref, saveStackPref, type StackId } from "$lib/trainer/catalog";

  let editor = $state<EditorId>("vim");
  let stack = $state<StackId>("python");
  let drillId = $state("");
  let pos = $state(0);
  let misses = $state(0);
  let cleared = $state<Record<string, boolean>>({});
  let flash = $state(false);

  const drills = $derived(drillsFor(editor, stack));
  const drill = $derived(drills.find((item) => item.id === drillId) ?? drills[0]);
  const compiled = $derived(drill ? (drill.edit ? { steps: editSteps(drill.edit), glyphs: [] } : compile(drill.tokens)) : { steps: [], glyphs: [] });
  const steps = $derived(compiled.steps);
  const view = $derived(drill?.edit ? editView(drill.edit, pos) : null);

  function chordName(event: KeyboardEvent): string | null {
    if (event.key === "Shift" || event.key === "Control" || event.key === "Alt" || event.key === "Meta") return null;
    const step = steps[pos];
    if (editor === "acme" && step?.kind === "vim" && /^B[123]$/.test(step.key) && !event.altKey && !event.ctrlKey && !event.metaKey) {
      if (event.key === "1") return "B1";
      if (event.key === "2") return "B2";
      if (event.key === "3") return "B3";
    }
    if (event.altKey && !event.ctrlKey && !event.metaKey) {
      const key = event.key.length === 1 ? event.key.toLowerCase() : event.key;
      return `Alt+${key}`;
    }
    if (event.ctrlKey || event.metaKey) {
      const key = event.key.length === 1 ? event.key.toLowerCase() : event.key;
      return `Control+${key}`;
    }
    return event.key;
  }

  async function persist() {
    await fetch("/api/trainer/progress", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(cleared),
    });
  }

  async function hit(keyName: string) {
    const result = applyKey(steps, pos, keyName);
    if (result.miss) {
      misses += 1;
      flash = true;
      window.setTimeout(() => (flash = false), 140);
      return;
    }
    if (result.pos === pos) return;
    pos = result.pos;
    if (pos >= steps.length && drill) {
      cleared = { ...cleared, [clearKey(editor, stack, drill.id)]: true };
      await persist();
    }
  }

  function onKey(event: KeyboardEvent) {
    if (!drill) return;
    const keyName = chordName(event);
    if (!keyName) return;
    if (event.key === "Tab" || event.ctrlKey || event.metaKey || event.altKey || keyName.startsWith("B")) event.preventDefault();
    if (event.key.length === 1 || event.key === "Escape" || event.key === "Enter" || event.key === "Backspace" || event.key === "Tab") event.preventDefault();
    void hit(keyName);
  }

  function chooseEditor(next: EditorId) {
    editor = next;
    saveEditorPref(next);
    drillId = "";
    pos = 0;
    misses = 0;
  }

  function chooseStack(next: StackId) {
    stack = next;
    saveStackPref(next);
    drillId = "";
    pos = 0;
    misses = 0;
  }

  function chooseDrill(id: string) {
    drillId = id;
    pos = 0;
    misses = 0;
  }

  onMount(() => {
    editor = loadEditorPref();
    stack = loadStackPref();
    void fetch("/api/trainer/progress")
      .then((response) => (response.ok ? response.json() : {}))
      .then((value) => {
        cleared = value && typeof value === "object" ? (value as Record<string, boolean>) : {};
      });
    setAppKeys((event: KeyboardEvent, mode: Mode) => {
      if (mode !== "normal") return false;
      if (event.key === ":" || event.key === "?" || event.key === "f") return false;
      onKey(event);
      return true;
    });
    queueMicrotask(() => document.getElementById("trainer-stage")?.focus());
  });
  onDestroy(() => setAppKeys(null));
</script>

<div class="mt-8 grid gap-6 lg:grid-cols-[14rem_1fr]">
  <div>
    <h1 class="mb-3 text-xl font-semibold">trainer</h1>
    <div class="mb-4 flex flex-wrap gap-1">
      {#each EDITORS as item}
        <Button size="sm" variant={editor === item.id ? "secondary" : "ghost"} onclick={() => chooseEditor(item.id)}>{item.label}</Button>
      {/each}
    </div>
    <label class="mb-4 grid gap-1 text-sm">
      Stack
      <select class="border bg-transparent px-2 py-1" value={stack} onchange={(event) => chooseStack(event.currentTarget.value as StackId)}>
        {#each STACKS as item}
          <option value={item.id}>{item.label}</option>
        {/each}
      </select>
    </label>
    <ol class="grid gap-1 text-sm">
      {#each drills as item}
        <li>
          <button class={`text-left ${item.id === drill?.id ? "font-semibold" : ""}`} type="button" onclick={() => chooseDrill(item.id)}>
            {item.title}
            {#if cleared[clearKey(editor, stack, item.id)]}<span class="text-muted-foreground"> · done</span>{/if}
          </button>
        </li>
      {/each}
    </ol>
  </div>
  {#if drill}
    <div id="trainer-stage" role="application" aria-label="Drill" tabindex="0" class="outline-none">
      <p class="text-sm text-muted-foreground">{drill.insight}</p>
      <p class="mt-2 text-sm">{hintFor(steps, pos)}</p>
      <p class="mt-1 font-mono text-sm">Next {stepLabel(steps[pos]) || "done"} · {misses} misses</p>
      {#if view}
        <pre class={`mt-4 overflow-auto border p-3 font-mono text-sm ${flash ? "border-destructive" : ""}`}>{view.text}</pre>
      {:else}
        <div class={`mt-4 flex flex-wrap gap-1 ${flash ? "text-destructive" : ""}`}>
          {#each steps as step, index}
            <span class={`border px-1.5 py-0.5 font-mono text-xs ${index < pos ? "bg-muted" : index === pos ? "border-foreground" : "text-muted-foreground"}`}>{stepLabel(step)}</span>
          {/each}
        </div>
      {/if}
      {#if pos >= steps.length}
        <p class="mt-4 text-sm">Cleared.</p>
        <Button class="mt-2" size="sm" variant="outline" onclick={() => chooseDrill(drill.id)}>Again</Button>
      {/if}
    </div>
  {/if}
</div>
