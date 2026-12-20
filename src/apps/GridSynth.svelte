<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import type { Song, Step } from "$lib/apps";

  let { path, go }: { path: string; go: (href: string, event?: MouseEvent) => void } = $props();

  const CELLS = [
    ["osc1.wave", "enum", "sine,square,sawtooth,triangle"],
    ["osc1.freq", "exp", ""],
    ["osc1.level", "lin", ""],
    ["osc2.wave", "enum", "sine,square,sawtooth,triangle"],
    ["osc2.freq", "exp", ""],
    ["osc2.level", "lin", ""],
    ["filter.type", "enum", "lowpass,highpass,bandpass"],
    ["filter.cutoff", "exp", ""],
    ["env.attack", "lin", ""],
    ["env.release", "lin", ""],
    ["out.volume", "lin", ""],
  ] as const;

  const PIANO: Record<string, number> = {
    z: 0, s: 1, x: 2, d: 3, c: 4, v: 5, g: 6, b: 7, h: 8, n: 9, j: 10, m: 11,
    q: 12, "2": 13, w: 14, "3": 15, e: 16, r: 17, "5": 18, t: 19, "6": 20, y: 21, "7": 22, u: 23, i: 24,
  };
  const NAMES = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];

  let song = $state<Song | null>(null);
  let songs = $state<{ id: string; song: Song }[]>([]);
  let patternIndex = $state(0);
  let instrumentIndex = $state(0);
  let row = $state(0);
  let track = $state(0);
  let col = $state<"n" | "i" | "v" | "fx">("n");
  let playing = $state(false);
  let error = $state("");
  let status = $state("stopped");

  let ctx: AudioContext | null = null;
  let timer = 0;
  let nextTime = 0;
  let playRowIndex = 0;
  let orderPos = 0;
  let mode: "song" | "pattern" = "song";

  const page = $derived(
    path.startsWith("/grid-synth/instrument") ? "instrument"
      : path.startsWith("/grid-synth/order") ? "order"
        : path.startsWith("/grid-synth/songs") ? "songs"
          : "pattern",
  );

  function noteName(semitone: number, octave: number) {
    const name = NAMES[((semitone % 12) + 12) % 12];
    const oct = octave + Math.floor(semitone / 12);
    return `${name}${oct}`;
  }

  function noteHz(note: string) {
    if (!note || note === "OFF") return 0;
    const sharp = note[1] === "#";
    const letter = note[0];
    const oct = Number(note.slice(-1));
    const idx = NAMES.indexOf(sharp ? `${letter}#` : `${letter}-`);
    if (idx < 0 || !Number.isFinite(oct)) return 0;
    const midi = (oct + 1) * 12 + idx;
    return 440 * 2 ** ((midi - 69) / 12);
  }

  function ensure() {
    if (ctx) return ctx;
    ctx = new AudioContext();
    return ctx;
  }

  function playNote(note: string, ins: number, vel: number) {
    if (!song) return;
    const audio = ensure();
    void audio.resume();
    const patch = song.instruments[ins]?.patch ?? song.instruments[0]?.patch;
    if (!patch) return;
    const hz = noteHz(note);
    const now = audio.currentTime;
    const osc = audio.createOscillator();
    const gain = audio.createGain();
    const filter = audio.createBiquadFilter();
    osc.type = (String(patch["osc1.wave"] || "sawtooth") as OscillatorType);
    osc.frequency.value = hz || Number(patch["osc1.freq"] || 220);
    filter.type = (String(patch["filter.type"] || "lowpass") as BiquadFilterType);
    filter.frequency.value = Number(patch["filter.cutoff"] || 1800);
    const volume = Math.max(0.0001, (vel > 0 ? vel : 64) / 80) * Number(patch["out.volume"] || 0.5);
    const attack = Number(patch["env.attack"] || 0.02);
    const release = Number(patch["env.release"] || 0.25);
    gain.gain.setValueAtTime(0.0001, now);
    gain.gain.linearRampToValueAtTime(volume, now + attack);
    gain.gain.linearRampToValueAtTime(0.0001, now + attack + release);
    osc.connect(filter);
    filter.connect(gain);
    gain.connect(audio.destination);
    osc.start(now);
    osc.stop(now + attack + release + 0.02);
  }

  function schedule() {
    if (!playing || !song || !ctx) return;
    const look = ctx.currentTime + 0.12;
    while (nextTime < look) {
      const pattern = song.patterns[patternIndex] ?? song.patterns[song.order[orderPos] ?? 0];
      const currentPattern = mode === "song" ? song.patterns[song.order[orderPos] ?? 0] : pattern;
      const steps = currentPattern?.rows[playRowIndex] ?? [];
      steps.forEach((step, index) => {
        if (step.n && step.n !== "OFF") playNote(step.n, step.i >= 0 ? step.i : index, step.v);
      });
      row = playRowIndex;
      nextTime += 60 / song.bpm / song.lpb;
      playRowIndex += 1;
      const rows = currentPattern?.rows.length ?? 64;
      if (playRowIndex >= rows) {
        playRowIndex = 0;
        if (mode === "song") {
          orderPos = (orderPos + 1) % Math.max(1, song.order.length);
          patternIndex = song.order[orderPos] ?? 0;
        }
      }
    }
  }

  function start(next: "song" | "pattern") {
    if (!song) return;
    ensure();
    playing = true;
    mode = next;
    status = "playing";
    playRowIndex = next === "song" ? 0 : row;
    orderPos = 0;
    nextTime = (ctx?.currentTime ?? 0) + 0.05;
    window.clearInterval(timer);
    timer = window.setInterval(schedule, 25);
    schedule();
  }

  function stop() {
    playing = false;
    status = "stopped";
    window.clearInterval(timer);
  }

  function cell(step: Step | undefined, key: "n" | "i" | "v" | "fx") {
    if (!step) return key === "n" ? "---" : "..";
    if (key === "n") return step.n || "---";
    if (key === "i") return step.i >= 0 ? String(step.i).padStart(2, "0") : "..";
    if (key === "v") return step.v >= 0 ? String(step.v).padStart(2, "0") : "..";
    return step.fx || "...";
  }

  function setStep(patch: Partial<Step>) {
    if (!song) return;
    const pattern = song.patterns[patternIndex];
    const current = pattern.rows[row][track];
    pattern.rows[row][track] = { ...current, ...patch };
    song = { ...song, patterns: [...song.patterns] };
  }

  async function save() {
    if (!song) return;
    const response = await fetch("/api/songs/current", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(song),
    });
    if (!response.ok) {
      error = "The song could not be saved.";
      return;
    }
    song = await response.json();
    status = "saved";
  }

  function onKey(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.tagName === "SELECT")) return;
    if (!path.startsWith("/grid-synth") || !song) return;
    if (event.key === " ") {
      event.preventDefault();
      if (playing) stop();
      else start("song");
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      start("pattern");
      return;
    }
    if (page !== "pattern") return;
    const pattern = song.patterns[patternIndex];
    if (event.key === "j") row = Math.min(pattern.rows.length - 1, row + 1);
    if (event.key === "k") row = Math.max(0, row - 1);
    if (event.key === "l") track = Math.min(song.tracks - 1, track + 1);
    if (event.key === "h") track = Math.max(0, track - 1);
    if (event.key === "1") go("/grid-synth");
    if (event.key === "2") go("/grid-synth/instrument");
    if (event.key === "3") go("/grid-synth/order");
    if (event.key === "4") go("/grid-synth/songs");
    const semi = PIANO[event.key];
    if (semi !== undefined) {
      event.preventDefault();
      const note = noteName(semi, song.octave);
      setStep({ n: note, i: instrumentIndex, v: 64 });
      playNote(note, instrumentIndex, 64);
      row = Math.min(pattern.rows.length - 1, row + song.editStep);
    }
    if (event.key === "Delete" || event.key === "Backspace") setStep({ n: "", i: -1, v: -1, fx: "" });
    if (event.key === "a") setStep({ n: "OFF" });
  }

  function nudge(id: string, direction: number) {
    if (!song) return;
    const patch = song.instruments[instrumentIndex].patch;
    const spec = CELLS.find((cell) => cell[0] === id);
    if (!spec) return;
    if (spec[1] === "enum") {
      const values = spec[2].split(",");
      const index = values.indexOf(String(patch[id]));
      patch[id] = values[(index + direction + values.length) % values.length];
    } else {
      const current = Number(patch[id] || 0);
      const step = id.includes("freq") || id.includes("cutoff") ? 10 : 0.01;
      patch[id] = Math.max(0, current + direction * step);
    }
    song = { ...song };
  }

  async function load() {
    error = "";
    const response = await fetch("/api/songs/current");
    if (!response.ok) {
      error = "The song could not be read.";
      return;
    }
    song = await response.json();
    if (page === "songs") {
      const list = await fetch("/api/songs");
      if (list.ok) songs = await list.json();
    }
  }

  onMount(() => {
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      stop();
    };
  });

  $effect(() => {
    path;
    void load();
  });
</script>

{#if error}
  <p class="mt-8 text-sm text-muted-foreground">{error}</p>
{:else if song}
  <div class="mt-8 mb-4 flex flex-wrap items-baseline gap-3">
    <h1 class="text-xl font-semibold">grid-synth</h1>
    <nav class="flex gap-3 text-sm">
      <a href="/grid-synth" onclick={(event) => go("/grid-synth", event)}>Pattern</a>
      <a href="/grid-synth/instrument" onclick={(event) => go("/grid-synth/instrument", event)}>Instrument</a>
      <a href="/grid-synth/order" onclick={(event) => go("/grid-synth/order", event)}>Order</a>
      <a href="/grid-synth/songs" onclick={(event) => go("/grid-synth/songs", event)}>Songs</a>
    </nav>
    <span class="ml-auto text-sm text-muted-foreground">{song.name} · {song.bpm} bpm · {status}</span>
    <Button size="sm" variant="outline" onclick={() => (playing ? stop() : start("song"))}>{playing ? "Stop" : "Play"}</Button>
    <Button size="sm" onclick={() => void save()}>Save</Button>
  </div>

  {#if page === "pattern"}
    <div class="overflow-auto">
      <table class="w-full border-collapse font-mono text-xs">
        <thead>
          <tr class="text-left text-muted-foreground">
            <th class="py-1 pr-2">#</th>
            {#each Array(song.tracks) as _, trackIndex}
              <th class="py-1 pr-3" colspan="3">Track {trackIndex}</th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each song.patterns[patternIndex].rows as steps, rowIndex}
            <tr class={rowIndex === row ? "bg-muted" : ""}>
              <td class="py-0.5 pr-2 text-muted-foreground">{String(rowIndex).padStart(2, "0")}</td>
              {#each steps as step, trackIndex}
                <td class="pr-2"><button type="button" class={rowIndex === row && trackIndex === track ? "font-semibold" : ""} onclick={() => { row = rowIndex; track = trackIndex; }}>{cell(step, "n")}</button></td>
                <td class="pr-2 text-muted-foreground">{cell(step, "i")}</td>
                <td class="pr-3 text-muted-foreground">{cell(step, "v")}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="mt-3 text-sm text-muted-foreground">hjkl move · piano keys write notes · Space plays · Enter plays the pattern</p>
  {:else if page === "instrument"}
    <p class="mb-3 text-sm text-muted-foreground">{song.instruments[instrumentIndex]?.name}</p>
    <div class="flex flex-wrap gap-2">
      {#each song.instruments as instrument, index}
        <Button size="sm" variant={index === instrumentIndex ? "secondary" : "ghost"} onclick={() => (instrumentIndex = index)}>{instrument.name}</Button>
      {/each}
    </div>
    <div class="mt-4 grid gap-2 sm:grid-cols-2">
      {#each CELLS as item}
        <div class="flex items-center justify-between border px-2 py-2 text-sm">
          <span>{item[0]}</span>
          <span class="flex items-center gap-2 font-mono">
            <button type="button" onclick={() => nudge(item[0], -1)}>−</button>
            <span>{song.instruments[instrumentIndex].patch[item[0]]}</span>
            <button type="button" onclick={() => nudge(item[0], 1)}>+</button>
          </span>
        </div>
      {/each}
    </div>
  {:else if page === "order"}
    <ol class="grid gap-1 font-mono text-sm">
      {#each song.order as pattern, slot}
        <li>{String(slot).padStart(2, "0")} · {String(pattern).padStart(2, "0")}</li>
      {/each}
    </ol>
  {:else}
    <ul class="grid gap-2 text-sm">
      {#each songs as item}
        <li><button type="button" onclick={() => { song = item.song; void save(); }}>{item.song.name || item.id}</button></li>
      {/each}
    </ul>
  {/if}
{/if}
