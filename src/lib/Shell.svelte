<script lang="ts">
  import { onMount } from "svelte";
  import {
    currentAppCommand,
    currentAppKeys,
    followNav,
    hintTargets,
    jumpNav,
    argumentText,
    findBinding,
    matchCommand,
    moveNav,
    prefixCommand,
    typingTarget,
    type KeyBinding,
    type Command,
    type Mode,
  } from "./keys";

  let {
    brand,
    path,
    tags,
    status,
    home = false,
    bindings = [],
    commands,
    go,
    run,
    keys,
    children,
  }: {
    brand: string;
    path: string;
    tags: { key: string; name: string; href: string }[];
    status: string;
    home?: boolean;
    bindings?: KeyBinding[];
    commands: Command[];
    go: (href: string) => void;
    run: (line: string) => string | void | Promise<string | void>;
    keys?: (event: KeyboardEvent, mode: Mode) => boolean;
    children: import("svelte").Snippet;
  } = $props();

  let mode = $state<Mode>("normal");
  let line = $state("");
  let message = $state("");
  let help = $state(false);
  let hints = $state<{ label: string; left: number; top: number }[]>([]);
  let hintQuery = $state("");
  let hintEls: { el: HTMLElement; label: string }[] = [];
  let clock = $state("");
  let pending = $state("");
  let appMode = $state("");
  let completion = $state(0);
  let query = $state("");
  let valueChosen = $state(false);
  let history: string[] = [];

  const matches = $derived(matchCommand(commands, query, home ? 0 : 12));
  const launcherOpen = $derived(home || mode === "command");
  let wasHome = false;

  $effect(() => {
    const index = completion;
    if (!launcherOpen || !matches.length) return;
    queueMicrotask(() => {
      document.querySelectorAll(".completions li")[index]?.scrollIntoView({ block: "nearest" });
    });
  });

  $effect(() => {
    if (home) {
      wasHome = true;
      if (mode !== "command") setMode("command");
      else queueMicrotask(() => document.getElementById("vim-cmd")?.focus());
      return;
    }
    if (wasHome) {
      wasHome = false;
      if (mode === "command") setMode("normal");
    }
  });

  function setMode(next: Mode) {
    mode = next;
    document.body.dataset.vimMode = next;
    if (next !== "hint") {
      hints = [];
      hintQuery = "";
      hintEls = [];
    }
    if (next === "command") {
      line = "";
      query = "";
      completion = 0;
      valueChosen = false;
      queueMicrotask(() => document.getElementById("vim-cmd")?.focus());
    }
  }

  function flash(text: string) {
    message = text;
  }

  function openHints() {
    hintEls = hintTargets();
    hints = hintEls.map((item) => {
      const rect = item.el.getBoundingClientRect();
      return { label: item.label, left: rect.left, top: rect.top };
    });
    hintQuery = "";
    setMode("hint");
  }

  function typeHint(key: string) {
    hintQuery += key;
    const hit = hintEls.find((item) => item.label === hintQuery);
    if (hit) {
      hit.el.click();
      hit.el.focus();
      setMode("normal");
      return;
    }
    if (!hintEls.some((item) => item.label.startsWith(hintQuery))) setMode("normal");
  }

  function completionLine(hit: Command) {
    const prefix = prefixCommand(commands, query);
    return prefix ? `${prefix.name} ${hit.name}` : hit.name;
  }

  function commandToRun() {
    const typed = query.trim().replace(/^:/, "");
    const prefix = prefixCommand(commands, query);
    if (prefix) {
      const hit = matches[completion];
      const typedValue = (argumentText(query) ?? "").trim();
      if (hit && (typedValue || valueChosen)) return `${prefix.name} ${hit.name}`;
      return typed;
    }
    if (!typed && !home) return "";
    const hit = matches[completion];
    if (!hit) return typed;
    const rest = typed.split(/\s+/).slice(1).join(" ");
    return rest ? `${hit.name} ${rest}` : hit.name;
  }

  function clearLauncher() {
    line = "";
    query = "";
    completion = 0;
    valueChosen = false;
    queueMicrotask(() => document.getElementById("vim-cmd")?.focus());
  }

  function closeCommand() {
    if (home) {
      clearLauncher();
      return;
    }
    setMode("normal");
  }

  function openPrefix(command: string) {
    setMode("command");
    line = `${command} `;
    query = line;
    completion = 0;
    valueChosen = false;
    queueMicrotask(() => document.getElementById("vim-cmd")?.focus());
  }

  function execute(raw: string) {
    const text = raw.trim().replace(/^:/, "");
    if (!text) return;
    history = [text, ...history.filter((item) => item !== text)].slice(0, 40);
    const app = currentAppCommand();
    void Promise.resolve(app ? app(text) : undefined).then((handled) => {
      if (handled !== undefined) {
        if (handled) flash(handled);
        return;
      }
      return Promise.resolve(run(text)).then((result) => {
        if (result) flash(result);
      });
    });
  }

  function onKey(event: KeyboardEvent) {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    if (help && (event.key === "Escape" || event.key === "?" || event.key === "q")) {
      help = false;
      event.preventDefault();
      return;
    }
    if (event.key === "Escape" && (mode === "command" || home)) {
      event.preventDefault();
      closeCommand();
      return;
    }
    if (home && event.key === ":") {
      event.preventDefault();
      document.getElementById("vim-cmd")?.focus();
      return;
    }
    if (mode === "command" || home) return;
    if (mode === "hint") {
      event.preventDefault();
      if (event.key === "Escape") setMode("normal");
      else if (event.key.length === 1) typeHint(event.key);
      return;
    }
    const app = currentAppKeys();
    if (app && app(event, mode)) return;
    if (typingTarget(event.target) && mode !== "normal") return;
    if (typingTarget(event.target) && event.key !== "Escape") return;
    if (mode === "normal" && !typingTarget(event.target)) {
      const binding = findBinding(event.key, bindings);
      if (binding) {
        event.preventDefault();
        if (binding.prefix) openPrefix(binding.command);
        else execute(binding.command);
        return;
      }
    }
    if (keys && keys(event, mode)) return;
    if (event.key === "Escape") {
      pending = "";
      setMode("normal");
      (document.activeElement as HTMLElement | null)?.blur();
      return;
    }
    if (mode === "insert") return;
    if (event.key === ":") {
      event.preventDefault();
      setMode("command");
      return;
    }
    if (event.key === "f") {
      event.preventDefault();
      openHints();
      return;
    }
    if (event.key === "?") {
      event.preventDefault();
      help = true;
      return;
    }
    if (event.key === "i") {
      const field = document.querySelector<HTMLElement>("input, textarea");
      if (field) {
        event.preventDefault();
        setMode("insert");
        field.focus();
      }
      return;
    }
    const tag = tags.find((item) => item.key === event.key);
    if (tag) {
      event.preventDefault();
      go(tag.href);
      return;
    }
    if (event.key === "j") {
      event.preventDefault();
      moveNav(1);
      return;
    }
    if (event.key === "k") {
      event.preventDefault();
      moveNav(-1);
      return;
    }
    if (event.key === "g") {
      if (pending === "g") {
        jumpNav("first");
        pending = "";
      } else pending = "g";
      return;
    }
    if (event.key === "G") {
      event.preventDefault();
      jumpNav("last");
      return;
    }
    if (event.key === "Enter" || event.key === "l") {
      if (document.activeElement?.closest("[data-nav]")) {
        event.preventDefault();
        followNav();
      }
      return;
    }
    if (event.key === "h" || event.key === "u") {
      const parts = path.split("/").filter(Boolean);
      if (parts.length) {
        event.preventDefault();
        parts.pop();
        go(parts.length ? `/${parts.join("/")}` : "/");
      }
      return;
    }
    if (event.key === "/") {
      const filter = document.querySelector<HTMLInputElement>("[data-filter]");
      if (filter) {
        event.preventDefault();
        setMode("insert");
        filter.focus();
      }
    }
    pending = "";
  }

  function onCmd(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      closeCommand();
      return;
    }
    if (home && event.key === ":") {
      event.preventDefault();
      return;
    }
    if (event.key === "Tab") {
      event.preventDefault();
      if (!matches.length) return;
      completion = (completion + (event.shiftKey ? -1 : 1) + matches.length) % matches.length;
      const hit = matches[completion];
      if (hit) {
        line = completionLine(hit);
        if (prefixCommand(commands, query)) valueChosen = true;
      }
      return;
    }
    if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      event.preventDefault();
      if (!matches.length) return;
      const delta = event.key === "ArrowDown" ? 1 : -1;
      completion = Math.max(0, Math.min(matches.length - 1, completion + delta));
      const hit = matches[completion];
      if (hit) {
        line = completionLine(hit);
        if (prefixCommand(commands, query)) valueChosen = true;
      }
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      const value = commandToRun();
      if (home) clearLauncher();
      else setMode("normal");
      execute(value);
    }
  }

  function onFocus(event: FocusEvent) {
    if (mode === "command" || mode === "hint" || home) return;
    if (typingTarget(event.target)) setMode("insert");
  }

  function onBlur() {
    queueMicrotask(() => {
      if (home && !help) {
        document.getElementById("vim-cmd")?.focus();
        return;
      }
      if (mode === "insert" && !typingTarget(document.activeElement) && !document.body.dataset.appMode) {
        setMode("normal");
      }
    });
  }

  onMount(() => {
    const tick = () => {
      clock = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
    };
    tick();
    const timer = window.setInterval(tick, 15000);
    const sync = () => {
      appMode = document.body.dataset.appMode || "";
    };
    const observer = new MutationObserver(sync);
    observer.observe(document.body, { attributes: true, attributeFilter: ["data-app-mode"] });
    window.addEventListener("keydown", onKey);
    window.addEventListener("focusin", onFocus);
    window.addEventListener("focusout", onBlur);
    return () => {
      window.clearInterval(timer);
      observer.disconnect();
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("focusin", onFocus);
      window.removeEventListener("focusout", onBlur);
    };
  });
</script>

<div class="shell" class:home={home}>
  <header class="dwmbar" aria-label="Status">
    <span class="mode">{(appMode || mode).toUpperCase()}</span>
    <a class="brand" href="/" data-nav onclick={(event) => { event.preventDefault(); go("/"); }}>{brand}</a>
    {#if tags.length}
      {#each tags as tag}
        <a
          class="tag"
          class:here={path === tag.href || (tag.href !== "/" && path.startsWith(tag.href))}
          href={tag.href}
          data-nav
          onclick={(event) => { event.preventDefault(); go(tag.href); }}
        >{tag.key} {tag.name}</a>
      {/each}
    {/if}
    <span class="grow"></span>
    <span class="msg" role="status">{message}</span>
    <span class="stat">{status}</span>
    <span class="stat">{clock}</span>
  </header>

  <main id="content" class="work">
    {#if home}
      <div class="launcher">
        <label class="line">
          <span>:</span>
          <input id="vim-cmd" bind:value={line} onkeydown={onCmd} oninput={() => { query = line; completion = 0; valueChosen = false; }} autocomplete="off" spellcheck="false" aria-label="Command" />
        </label>
        {#if matches.length}
          <ul class="completions" role="listbox">
            {#each matches as item, index}
              <li class:active={index === completion}><span>{item.name}</span><span class="muted">{item.desc}</span></li>
            {/each}
          </ul>
        {/if}
      </div>
    {:else}
      {@render children()}
    {/if}
  </main>

  {#if mode === "command" && !home}
    <div class="cmdline">
      {#if matches.length}
        <ul class="completions" role="listbox">
          {#each matches as item, index}
            <li class:active={index === completion}><span>{item.name}</span><span class="muted">{item.desc}</span></li>
          {/each}
        </ul>
      {/if}
      <label class="line">
        <span>:</span>
        <input id="vim-cmd" bind:value={line} onkeydown={onCmd} oninput={() => { query = line; completion = 0; valueChosen = false; }} autocomplete="off" spellcheck="false" aria-label="Command" />
      </label>
    </div>
  {/if}

  <footer class="statusline">
    <span>{home ? "type to filter · Enter runs · Esc clears" : ": command · f hint · j/k move · h back · ? help"}</span>
    <span class="mono">{path}</span>
  </footer>

  {#if hints.length}
    <div class="hint-layer" aria-hidden="true">
      {#each hints as hint}
        {#if hint.label.startsWith(hintQuery)}
          <span class="hint-tag" style={`left:${hint.left}px;top:${hint.top}px`}>{hint.label}</span>
        {/if}
      {/each}
    </div>
  {/if}

  {#if help}
    <div class="help-overlay" role="dialog" aria-modal="true" aria-label="Keys">
      <div class="help-panel">
        <p class="help-head">keys <span>Esc</span></p>
        <p><kbd>Esc</kbd> normal · <kbd>i</kbd> insert · <kbd>:</kbd> command · <kbd>f</kbd> hint</p>
        <p><kbd>j</kbd><kbd>k</kbd> move · <kbd>Enter</kbd> open · <kbd>h</kbd> back · <kbd>g</kbd><kbd>g</kbd> top · <kbd>G</kbd> end</p>
        <p><kbd>/</kbd> filter · <kbd>?</kbd> this list</p>
        <p>The homepage is the command launcher. Type to filter. Enter runs the highlighted command. Escape clears it.</p>
        <p>On other pages, type <kbd>:</kbd> and a command. Tab completes. Up and Down move the command list. Escape closes the command bar. Apps keep their own keys.</p>
        <p><kbd>o</kbd> launch · <kbd>s</kbd> start · <kbd>x</kbd> stop · <kbd>r</kbd> restart. Each waits for a service. Enter with no name uses the selected service.</p>
      </div>
    </div>
  {/if}
</div>
