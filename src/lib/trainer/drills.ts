export type Quiz = {
  q: string;
  options: string[];
  answer: number;
};

export type Mode = "NORMAL" | "INSERT";

export type Token =
  | {
      t: "key";
      key: string;
      hint: string;
      label?: string;
      breakBefore?: boolean;
      enters?: Mode;
      fill?: string;
    }
  | { t: "text"; text: string }
  | { t: "pair"; open: string; close: string; inner: Token[] }
  | { t: "snippet"; trigger: string; body: string }
  | { t: "complete"; prefix: string; name: string; inner: Token[] }
  | { t: "surround"; word: string; wrap: string }
  | { t: "cs"; word: string }
  | { t: "ysds"; word: string };

export type EditFrame = {
  key: string;
  hint: string;
  mode: Mode;
  text: string;
  row: number;
  col: number;
  typed?: boolean;
  /** ed: command line being built (e.g. `2s/foo/bar/`) */
  cmdline?: string;
  /** ed: last print/echo from p/n/l */
  echo?: string;
};

export type EditScript = {
  text: string;
  row: number;
  col: number;
  mode: Mode;
  frames: EditFrame[];
  cmdline?: string;
  echo?: string;
};

export type EditorId = "vim" | "emacs" | "ed" | "acme";

export type Drill = {
  id: string;
  title: string;
  difficulty: string;
  insight: string;
  complexity: string;
  why: string;
  quiz?: Quiz;
  tokens: Token[];
  edit?: EditScript;
  /** write = skeleton; edit = motion/chord katas; build = full-app sequence */
  lane?: "write" | "edit" | "build";
  /** Language tag shown in the chrome */
  lang?: string;
  /** Finished source shown as a bird's-eye target preview */
  target?: string;
};

export type FlowRow = {
  level: number;
  source: string;
  cursorLevel?: number;
  cursorColon?: boolean;
};

/** Indent + join flow rows into the finished source block. */
export function rowsToSource(rows: FlowRow[]): string {
  return rows.map((r) => `${" ".repeat(4 * r.level)}${r.source}`).join("\n");
}

export type Step =
  | { kind: "vim"; key: string; hint: string; enters?: Mode }
  | { kind: "char"; ch: string; hint?: string }
  | { kind: "jump"; hint: string }
  | { kind: "expand"; hint: string }
  | { kind: "accept"; hint: string; menu: string };

export type Glyph = {
  id: string;
  step: number;
  kind: "key" | "ch" | "fill" | "auto";
  label: string;
  breakBefore?: boolean;
  confirm?: number;
  hideAt?: number;
};

const CLOSER: Record<string, string> = { "(": ")", "[": "]", "{": "}", '"': '"', "'": "'" };
const FUNCS = [
  { name: "enumerate", prefix: "en" },
  { name: "maxDepth", prefix: "maxD" },
  { name: "append", prefix: "ap" },
  { name: "range", prefix: "ra" },
  { name: "len", prefix: "le" },
  { name: "max", prefix: "ma" },
  { name: "min", prefix: "mi" },
  { name: "pop", prefix: "po" },
];

function matchPair(source: string, openAt: number): number {
  const open = source[openAt]!;
  const close = CLOSER[open];
  if (!close) throw new Error(`not a pair: ${open}`);
  if (open === '"' || open === "'") {
    for (let i = openAt + 1; i < source.length; i++) {
      if (source[i] === open && source[i - 1] !== "\\") return i;
    }
    throw new Error(`unclosed ${open} in ${source}`);
  }
  let depth = 0;
  for (let i = openAt; i < source.length; i++) {
    const ch = source[i]!;
    if (ch === '"' || ch === "'") {
      try {
        i = matchPair(source, i);
      } catch {
        /* treat as plain text further down */
      }
      continue;
    }
    if (ch === open) depth += 1;
    else if (ch === close) {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  throw new Error(`unclosed ${open} in ${source}`);
}

export function parseCode(source: string): Token[] {
  const out: Token[] = [];
  let i = 0;
  while (i < source.length) {
    const prev = i === 0 ? "" : source[i - 1]!;
    const boundary = i === 0 || /[^A-Za-z0-9_]/.test(prev);
    const fn = boundary ? FUNCS.find((item) => source.startsWith(`${item.name}(`, i)) : undefined;
    if (fn) {
      const openAt = i + fn.name.length;
      const closeAt = matchPair(source, openAt);
      out.push({
        t: "complete",
        prefix: fn.prefix,
        name: fn.name,
        inner: parseCode(source.slice(openAt + 1, closeAt)),
      });
      i = closeAt + 1;
      continue;
    }
    const ch = source[i]!;
    if (ch === '"' || ch === "'") {
      try {
        const closeAt = matchPair(source, i);
        out.push({ t: "pair", open: ch, close: ch, inner: [{ t: "text", text: source.slice(i + 1, closeAt) }] });
        i = closeAt + 1;
        continue;
      } catch {
        out.push({ t: "text", text: ch });
        i += 1;
        continue;
      }
    }
    if (CLOSER[ch]) {
      try {
        const closeAt = matchPair(source, i);
        out.push({
          t: "pair",
          open: ch,
          close: source[closeAt]!,
          inner: parseCode(source.slice(i + 1, closeAt)),
        });
        i = closeAt + 1;
        continue;
      } catch {
        out.push({ t: "text", text: ch });
        i += 1;
        continue;
      }
    }
    out.push({ t: "text", text: ch });
    i += 1;
  }
  return out;
}

function structure(source: string): Token[] {
  if (source.startsWith("def ")) return [{ t: "snippet", trigger: "fn", body: source }];
  if (source.startsWith("defn ")) return [{ t: "snippet", trigger: "dn", body: source }];
  if (source.startsWith("fn ")) return [{ t: "snippet", trigger: "fn", body: source }];
  if (source.startsWith("for ")) return [{ t: "snippet", trigger: "for", body: source }];
  if (source.startsWith("if ")) return [{ t: "snippet", trigger: "if", body: source }];
  if (source.startsWith("while ")) return [{ t: "snippet", trigger: "wh", body: source }];
  if (source.startsWith("class ")) return [{ t: "snippet", trigger: "cl", body: source }];
  if (source.startsWith("export ")) return [{ t: "snippet", trigger: "ex", body: source }];
  if (source.startsWith("import ")) return [{ t: "snippet", trigger: "im", body: source }];
  if (source.startsWith("\"use client\"")) return [{ t: "snippet", trigger: "uc", body: source }];
  if (source.startsWith("#[tauri::command]")) return [{ t: "snippet", trigger: "tc", body: source }];
  if (/^:\s+\S/.test(source)) return [{ t: "snippet", trigger: ":", body: source }];
  if (source.startsWith("(defun ")) return [{ t: "snippet", trigger: "df", body: source }];
  if (source.startsWith("#!/")) return [{ t: "snippet", trigger: "sh", body: source }];
  return parseCode(source);
}

export function labelFor(keyName: string): string {
  if (keyName === "Escape") return "Esc";
  if (keyName === "B1") return "B1";
  if (keyName === "B2") return "B2";
  if (keyName === "B3") return "B3";
  if (keyName === "Control+d") return "C-d";
  if (keyName === "Control+t") return "C-t";
  if (keyName === "Control+k") return "C-k";
  if (keyName === "Control+y") return "C-y";
  if (keyName === "Control+f") return "C-f";
  if (keyName === "Control+b") return "C-b";
  if (keyName === "Control+n") return "C-n";
  if (keyName === "Control+p") return "C-p";
  if (keyName === "Control+a") return "C-a";
  if (keyName === "Control+e") return "C-e";
  if (keyName.startsWith("Control+")) return `C-${keyName.slice("Control+".length)}`;
  if (keyName.startsWith("Alt+")) return `M-${keyName.slice("Alt+".length)}`;
  return keyName;
}

function key(
  keyName: string,
  hint: string,
  opts?: { breakBefore?: boolean; enters?: Mode; fill?: string },
): Token {
  return {
    t: "key",
    key: keyName,
    hint,
    label: labelFor(keyName),
    breakBefore: opts?.breakBefore,
    enters: opts?.enters,
    fill: opts?.fill,
  };
}

const esc = () => key("Escape", "Esc — leave insert", { enters: "NORMAL" });

function indentFill(want: number): string {
  return " ".repeat(4 * want);
}

/** Vim: leave insert, open a line with o/O, land at the right indent. */
function vimOpenLine(want: number, above = false): Token[] {
  const keys: Token[] = [
    esc(),
    above
      ? key("O", "O — open line above, enter insert", { breakBefore: true, enters: "INSERT" })
      : key("o", "o — open line below, enter insert", { breakBefore: true, enters: "INSERT" }),
  ];
  const last = keys[keys.length - 1]!;
  if (want > 0 && last.t === "key") last.fill = indentFill(want);
  return keys;
}

/** Emacs: C-j newline-and-indent (not plain Enter). Adjust with C-t / C-d. */
function emacsNewline(auto: number, want: number): Token[] {
  const keys: Token[] = [
    key("Control+j", "C-j — newline and indent", { breakBefore: true, enters: "INSERT" }),
  ];
  let at = auto;
  while (at < want) {
    keys.push(key("Control+t", "C-t — indent one level"));
    at += 1;
  }
  while (at > want) {
    keys.push(key("Control+d", "C-d — dedent one level"));
    at -= 1;
  }
  const last = keys[keys.length - 1]!;
  if (want > 0 && last.t === "key") last.fill = indentFill(want);
  return keys;
}

/**
 * Compile a write skeleton into editor-native keystrokes.
 * Vim: i / Esc / o · Emacs: C-j · (ed uses edWriteEdit — real line-editor session)
 */
export function flow(rows: FlowRow[], editor: EditorId = "vim"): Token[] {
  const out: Token[] = [];
  if (editor === "vim") {
    out.push(key("i", "i — insert at the cursor", { enters: "INSERT" }));
  }
  let prevLevel = 0;
  let prevColon = false;
  rows.forEach((row, index) => {
    if (index > 0) {
      const auto = prevColon ? prevLevel + 1 : prevLevel;
      if (editor === "vim") {
        out.push(...vimOpenLine(row.level));
      } else {
        out.push(...emacsNewline(auto, row.level));
      }
    }
    out.push(...structure(row.source));
    prevLevel = row.cursorLevel ?? row.level;
    prevColon = row.cursorColon ?? row.source.trimEnd().endsWith(":");
  });
  if (editor === "vim") out.push(esc());
  return out;
}

/**
 * Real ed session to enter `rows` into an empty buffer:
 *   a<Enter>
 *   line…<Enter>
 *   .<Enter>
 *   ,p<Enter>
 * No IDE snippets / autopair — only ed command syntax + literal input lines.
 */
export function edWriteEdit(rows: FlowRow[]): EditScript {
  const content = rows.map((r) => indentFill(r.level) + r.source);
  const frames: EditFrame[] = [];
  let text = "";
  let row = 0;
  let col = 0;
  let mode: Mode = "NORMAL";
  let cmdline = "";
  let echo = "";

  const push = (
    keyName: string,
    hint: string,
    opts: {
      text?: string;
      row?: number;
      col?: number;
      mode?: Mode;
      cmdline?: string;
      echo?: string;
      typed?: boolean;
    } = {},
  ) => {
    text = opts.text ?? text;
    row = opts.row ?? row;
    col = opts.col ?? col;
    mode = opts.mode ?? mode;
    cmdline = opts.cmdline ?? cmdline;
    echo = opts.echo ?? echo;
    frames.push({
      key: keyName,
      hint,
      text,
      row,
      col,
      mode,
      cmdline,
      echo,
      typed: opts.typed,
    });
  };

  push("a", "a — append text after the current line", { cmdline: "a", mode: "NORMAL", echo: "" });
  push("Enter", "Enter — run a; enter input mode", { cmdline: "", mode: "INSERT", echo: "" });

  const buf: string[] = [];
  for (const line of content) {
    let building = "";
    for (const ch of line) {
      building += ch;
      push(ch, `input ${ch === " " ? "␣" : ch}`, {
        text: [...buf, building].join("\n"),
        row: buf.length,
        col: building.length,
        mode: "INSERT",
        cmdline: "",
        typed: true,
      });
    }
    buf.push(line);
    push("Enter", "Enter — commit this input line", {
      text: buf.join("\n"),
      row: buf.length - 1,
      col: line.length,
      mode: "INSERT",
      cmdline: "",
    });
  }

  push(".", ". — a line with only a period ends input", {
    mode: "INSERT",
    cmdline: ".",
    text: buf.join("\n"),
    row: Math.max(0, buf.length - 1),
    col: 0,
  });
  push("Enter", "Enter — leave input; back to command mode", {
    mode: "NORMAL",
    cmdline: "",
    text: buf.join("\n"),
    row: Math.max(0, buf.length - 1),
    col: 0,
    echo: "",
  });

  push(",", ", — address: every line (1,$)", { cmdline: ",", mode: "NORMAL" });
  push("p", "p — print addressed lines", { cmdline: ",p", mode: "NORMAL" });
  push("Enter", "Enter — run ,p", {
    cmdline: "",
    mode: "NORMAL",
    echo: buf.join("\n"),
    row: Math.max(0, buf.length - 1),
    col: 0,
  });

  return { text: "", row: 0, col: 0, mode: "NORMAL", frames, cmdline: "", echo: "" };
}

/**
 * Acme write (starter): type into the body, then middle-click (B2) Put in the tag.
 * cmdline carries the tag word to execute (Put / Get / Edit …).
 */
export function acmeWriteEdit(rows: FlowRow[], file = "drill.txt"): EditScript {
  const content = rowsToSource(rows);
  const frames: EditFrame[] = [];
  let text = "";
  let row = 0;
  let col = 0;

  const push = (
    keyName: string,
    hint: string,
    opts: {
      text?: string;
      row?: number;
      col?: number;
      mode?: Mode;
      cmdline?: string;
      echo?: string;
      typed?: boolean;
    } = {},
  ) => {
    text = opts.text ?? text;
    row = opts.row ?? row;
    col = opts.col ?? col;
    frames.push({
      key: keyName,
      hint,
      text,
      row,
      col,
      mode: opts.mode ?? "INSERT",
      cmdline: opts.cmdline ?? "",
      echo: opts.echo ?? "",
      typed: opts.typed,
    });
  };

  const lines = content.split("\n");
  const buf: string[] = [];
  for (let li = 0; li < lines.length; li++) {
    const line = lines[li]!;
    let building = "";
    for (const ch of line) {
      building += ch;
      push(ch, `body ${ch === " " ? "␣" : ch}`, {
        text: [...buf, building].join("\n"),
        row: buf.length,
        col: building.length,
        mode: "INSERT",
        typed: true,
      });
    }
    buf.push(line);
    if (li < lines.length - 1) {
      push("Enter", "Enter — new line in body", {
        text: buf.join("\n"),
        row: buf.length - 1,
        col: line.length,
        mode: "INSERT",
      });
    }
  }

  push("B2", `B2 (middle-click) on Put in the tag — write ${file}`, {
    text: buf.join("\n"),
    row: Math.max(0, buf.length - 1),
    col: (buf[buf.length - 1] ?? "").length,
    mode: "NORMAL",
    cmdline: "Put",
    echo: `Put ${file}`,
  });

  return {
    text: "",
    row: 0,
    col: 0,
    mode: "INSERT",
    frames,
    cmdline: "",
    echo: "",
  };
}

/** Build the same write drill for Vim, Emacs, ed, or Acme. */
export function writeDrill(
  base: Omit<Drill, "tokens" | "edit"> & { lane?: Drill["lane"] },
  rows: FlowRow[],
  editor: EditorId,
): Drill {
  const target = base.target ?? rowsToSource(rows);
  if (editor === "ed") {
    return {
      ...base,
      id: `${base.id}-ed`,
      lane: base.lane ?? "write",
      tokens: [],
      edit: edWriteEdit(rows),
      target,
    };
  }
  if (editor === "acme") {
    const file = `${base.id.replace(/-acme$/, "")}.${base.lang ?? "txt"}`;
    return {
      ...base,
      id: `${base.id}-acme`,
      lane: base.lane ?? "write",
      tokens: [],
      edit: acmeWriteEdit(rows, file),
      target,
    };
  }
  return {
    ...base,
    id: `${base.id}-${editor}`,
    lane: base.lane ?? "write",
    tokens: flow(rows, editor),
    target,
  };
}

export function compile(tokens: Token[]): { steps: Step[]; glyphs: Glyph[] } {
  const steps: Step[] = [];
  const glyphs: Glyph[] = [];
  const pushGlyph = (glyph: Omit<Glyph, "id">) => {
    glyphs.push({ ...glyph, id: `${glyphs.length}` });
  };
  const emit = (list: Token[]) => {
    for (const token of list) {
      if (token.t === "key") {
        const step = steps.length;
        steps.push({ kind: "vim", key: token.key, hint: token.hint, enters: token.enters });
        pushGlyph({
          step,
          kind: "key",
          label: token.label ?? token.key,
          breakBefore: token.breakBefore,
        });
        if (token.fill) for (const ch of token.fill) pushGlyph({ step, kind: "fill", label: ch });
      } else if (token.t === "text") {
        for (const ch of token.text) {
          const step = steps.length;
          steps.push({ kind: "char", ch });
          pushGlyph({ step, kind: "ch", label: ch });
        }
      } else if (token.t === "pair") {
        const openStep = steps.length;
        steps.push({ kind: "char", ch: token.open, hint: `${token.open}${token.close} — autopair` });
        pushGlyph({ step: openStep, kind: "ch", label: token.open });
        emit(token.inner);
        const jump = steps.length;
        steps.push({ kind: "jump", hint: `Tab — jump out of ${token.close}` });
        pushGlyph({ step: openStep, kind: "auto", label: token.close, confirm: jump });
      } else if (token.t === "snippet") {
        for (const ch of token.trigger) {
          const step = steps.length;
          steps.push({ kind: "vim", key: ch, hint: `${token.trigger} — snippet, then Tab` });
          pushGlyph({ step, kind: "key", label: ch });
        }
        const expand = steps.length;
        steps.push({ kind: "expand", hint: `Tab — expand ${token.trigger}` });
        pushGlyph({ step: expand, kind: "key", label: "Tab" });
        for (const ch of token.body) pushGlyph({ step: expand, kind: "fill", label: ch });
      } else if (token.t === "complete") {
        for (const ch of token.prefix) {
          const step = steps.length;
          steps.push({ kind: "char", ch });
          pushGlyph({ step, kind: "ch", label: ch });
        }
        const accept = steps.length;
        steps.push({
          kind: "accept",
          hint: `${token.name}() — Tab or Enter inserts the call`,
          menu: `${token.name}()`,
        });
        for (const ch of token.name.slice(token.prefix.length)) pushGlyph({ step: accept, kind: "fill", label: ch });
        pushGlyph({ step: accept, kind: "auto", label: "(" });
        emit(token.inner);
        const jump = steps.length;
        steps.push({ kind: "jump", hint: "Tab — jump out of )" });
        pushGlyph({ step: accept, kind: "auto", label: ")", confirm: jump });
      } else if (token.t === "surround") {
        for (const ch of token.word) {
          const step = steps.length;
          steps.push({ kind: "char", ch });
          pushGlyph({ step, kind: "ch", label: ch });
        }
        const wordAt = glyphs.length;
        const keys: Array<[string, string]> = [
          ["Escape", "Esc — surround from normal mode"],
          ["y", "ysiw — you surround"],
          ["s", "ysiw — surround"],
          ["i", "ysiw — inner"],
          ["w", "ysiw — word"],
          [token.wrap, `ysiw${token.wrap} — wrap existing text`],
        ];
        let wrapStep = 0;
        for (const [name, hint] of keys) {
          wrapStep = steps.length;
          steps.push({
            kind: "vim",
            key: name,
            hint,
            enters: name === "Escape" ? "NORMAL" : undefined,
          });
        }
        steps.push({ kind: "vim", key: "a", hint: "a — append after the wrap", enters: "INSERT" });
        const open = token.wrap === ")" ? "(" : token.wrap === "]" ? "[" : token.wrap === "}" ? "{" : token.wrap;
        const wrapped: Glyph[] = [
          { id: "", step: wrapStep, kind: "auto", label: open },
          ...glyphs.splice(wordAt - token.word.length, token.word.length),
          { id: "", step: wrapStep, kind: "auto", label: token.wrap },
        ];
        glyphs.splice(wordAt - token.word.length, 0, ...wrapped);
        glyphs.forEach((glyph, index) => {
          glyph.id = `${index}`;
        });
        for (const [name] of keys) {
          const step = wrapStep - (keys.length - 1) + keys.findIndex((item) => item[0] === name);
          pushGlyph({
            step,
            kind: "key",
            label: name === "Escape" ? "Esc" : name,
          });
        }
        pushGlyph({ step: steps.length - 1, kind: "key", label: "a" });
      } else if (token.t === "cs") {
        for (const ch of token.word) {
          const step = steps.length;
          steps.push({ kind: "char", ch });
          pushGlyph({ step, kind: "ch", label: ch });
        }
        const wordAt = glyphs.length;
        const keys: Array<[string, string, Mode?]> = [
          ["Escape", "Esc — change surround from normal mode", "NORMAL"],
          ["y", "ysiw' — surround with quotes"],
          ["s", "ysiw' — surround"],
          ["i", "ysiw' — inner"],
          ["w", "ysiw' — word"],
          ["'", "ysiw' — single quotes"],
          ["c", "cs'\" — change surround"],
          ["s", "cs'\" — change surround"],
          ["'", "cs'\" — from '"],
          ['"', "cs'\" — to \""],
        ];
        let last = 0;
        const keySteps: number[] = [];
        for (const [name, hint, enters] of keys) {
          last = steps.length;
          keySteps.push(last);
          steps.push({ kind: "vim", key: name, hint, enters });
        }
        steps.push({ kind: "vim", key: "a", hint: "a — append after the quotes", enters: "INSERT" });
        const wrapped: Glyph[] = [
          { id: "", step: last, kind: "auto", label: '"' },
          ...glyphs.splice(wordAt - token.word.length, token.word.length),
          { id: "", step: last, kind: "auto", label: '"' },
        ];
        glyphs.splice(wordAt - token.word.length, 0, ...wrapped);
        glyphs.forEach((glyph, index) => {
          glyph.id = `${index}`;
        });
        keySteps.forEach((step, index) => {
          const name = keys[index]![0];
          pushGlyph({ step, kind: "key", label: name === "Escape" ? "Esc" : name });
        });
        pushGlyph({ step: steps.length - 1, kind: "key", label: "a" });
      } else {
        for (const ch of token.word) {
          const step = steps.length;
          steps.push({ kind: "char", ch });
          pushGlyph({ step, kind: "ch", label: ch });
        }
        const wordAt = glyphs.length;
        const keys: Array<[string, string, Mode?]> = [
          ["Escape", "Esc — surround from normal mode", "NORMAL"],
          ["y", "ysiw) — surround the word"],
          ["s", "ysiw) — surround"],
          ["i", "ysiw) — inner"],
          ["w", "ysiw) — word"],
          [")", "ysiw) — wrap in parens"],
          ["d", "ds) — delete surround"],
          ["s", "ds) — delete surround"],
          [")", "ds) — drop the parens"],
        ];
        const keySteps: number[] = [];
        for (const [name, hint, enters] of keys) {
          keySteps.push(steps.length);
          steps.push({ kind: "vim", key: name, hint, enters });
        }
        const show = keySteps[5]!;
        const hide = keySteps[8]!;
        const wrapped: Glyph[] = [
          { id: "", step: show, kind: "auto", label: "(", hideAt: hide },
          ...glyphs.splice(wordAt - token.word.length, token.word.length),
          { id: "", step: show, kind: "auto", label: ")", hideAt: hide },
        ];
        glyphs.splice(wordAt - token.word.length, 0, ...wrapped);
        glyphs.forEach((glyph, index) => {
          glyph.id = `${index}`;
        });
        keySteps.forEach((step, index) => {
          const name = keys[index]![0];
          pushGlyph({ step, kind: "key", label: name === "Escape" ? "Esc" : name });
        });
      }
    }
  };
  emit(tokens);
  return { steps, glyphs };
}

export function applyKey(steps: Step[], pos: number, keyName: string): { pos: number; miss: boolean } {
  const step = steps[pos];
  if (!step) return { pos, miss: false };
  if (step.kind === "accept") {
    return keyName === "Tab" || keyName === "Enter" ? { pos: pos + 1, miss: false } : { pos, miss: true };
  }
  if (step.kind === "jump" || step.kind === "expand") {
    return keyName === "Tab" ? { pos: pos + 1, miss: false } : { pos, miss: true };
  }
  if (step.kind === "vim") return keyName === step.key ? { pos: pos + 1, miss: false } : { pos, miss: true };
  return keyName === step.ch ? { pos: pos + 1, miss: false } : { pos, miss: true };
}

export function modeAt(steps: Step[], pos: number): Mode {
  let mode: Mode = "NORMAL";
  for (let i = 0; i < pos; i++) {
    const step = steps[i];
    if (step?.kind === "vim" && step.enters) mode = step.enters;
  }
  return mode;
}

export function hintFor(steps: Step[], pos: number): string {
  const step = steps[pos];
  if (!step) return "done";
  if (step.kind === "char") return step.hint ?? "type the next character";
  return step.hint;
}

export function menuFor(steps: Step[], pos: number): string | null {
  const step = steps[pos];
  return step?.kind === "accept" ? step.menu : null;
}

export function stepLabel(step: Step | undefined): string {
  if (!step) return "";
  if (step.kind === "vim") return labelFor(step.key);
  if (step.kind === "char") return step.ch === " " ? "␣" : step.ch;
  return "Tab";
}

export function editSteps(edit: EditScript): Step[] {
  return edit.frames.map((frame) =>
    frame.typed
      ? { kind: "char", ch: frame.key, hint: frame.hint }
      : { kind: "vim", key: frame.key, hint: frame.hint, enters: frame.mode },
  );
}

export function editView(edit: EditScript, pos: number) {
  if (pos <= 0) {
    return {
      text: edit.text,
      row: edit.row,
      col: edit.col,
      mode: edit.mode,
      cmdline: edit.cmdline ?? "",
      echo: edit.echo ?? "",
    };
  }
  const frame = edit.frames[Math.min(pos, edit.frames.length) - 1]!;
  return {
    text: frame.text,
    row: frame.row,
    col: frame.col,
    mode: frame.mode,
    cmdline: frame.cmdline ?? "",
    echo: frame.echo ?? "",
  };
}

function splitLines(text: string) {
  return text.split("\n");
}

function clampCol(line: string, col: number) {
  if (line.length === 0) return 0;
  return Math.max(0, Math.min(col, line.length - 1));
}

function nonBlank(line: string) {
  const at = line.search(/\S/);
  return at < 0 ? 0 : at;
}

const OPEN_PAIR: Record<string, string> = { "(": ")", "[": "]", "{": "}" };
const CLOSE_PAIR: Record<string, string> = { ")": "(", "]": "[", "}": "{" };

function matchBracket(text: string, row: number, col: number) {
  const lines = splitLines(text);
  const ch = lines[row]?.[col];
  if (!ch) return { row, col };
  if (OPEN_PAIR[ch]) {
    const close = OPEN_PAIR[ch];
    let depth = 0;
    for (let r = row; r < lines.length; r++) {
      const line = lines[r]!;
      for (let c = r === row ? col : 0; c < line.length; c++) {
        if (line[c] === ch) depth += 1;
        else if (line[c] === close) {
          depth -= 1;
          if (depth === 0) return { row: r, col: c };
        }
      }
    }
  }
  if (CLOSE_PAIR[ch]) {
    const open = CLOSE_PAIR[ch];
    let depth = 0;
    for (let r = row; r >= 0; r--) {
      const line = lines[r]!;
      for (let c = r === row ? col : line.length - 1; c >= 0; c--) {
        if (line[c] === ch) depth += 1;
        else if (line[c] === open) {
          depth -= 1;
          if (depth === 0) return { row: r, col: c };
        }
      }
    }
  }
  return { row, col };
}

function findForward(text: string, row: number, col: number, ch: string) {
  const line = splitLines(text)[row] ?? "";
  const at = line.indexOf(ch, col + 1);
  return { row, col: at < 0 ? col : at };
}

function motionJ(text: string, row: number, col: number, count: number) {
  const lines = splitLines(text);
  const next = Math.min(lines.length - 1, row + count);
  return { row: next, col: clampCol(lines[next] ?? "", col) };
}

function motionW(text: string, row: number, col: number) {
  const lines = splitLines(text);
  const word = (ch: string) => /[A-Za-z0-9_]/.test(ch);
  let r = row;
  let c = col;
  const step = () => {
    const line = lines[r] ?? "";
    if (c + 1 < line.length) {
      c += 1;
      return true;
    }
    if (r + 1 < lines.length) {
      r += 1;
      c = 0;
      return true;
    }
    return false;
  };
  if (!step()) return { row, col };
  while ((lines[r] ?? "")[c] === " ") {
    if (!step()) return { row: r, col: c };
  }
  const origin = (lines[row] ?? "")[col] ?? "";
  const startedInWord = word(origin);
  if (r === row && startedInWord && word((lines[r] ?? "")[c] ?? "")) {
    while (word((lines[r] ?? "")[c] ?? "")) {
      if (!step()) return { row: r, col: c };
    }
    while ((lines[r] ?? "")[c] === " ") {
      if (!step()) return { row: r, col: c };
    }
  }
  return { row: r, col: c };
}

function shiftLine(text: string, row: number) {
  const lines = splitLines(text);
  lines[row] = `    ${lines[row] ?? ""}`;
  return { text: lines.join("\n"), col: nonBlank(lines[row]!) };
}

function changeInside(text: string, row: number, col: number) {
  const lines = splitLines(text);
  const line = lines[row] ?? "";
  const open = line[col] ?? "";
  const close = OPEN_PAIR[open];
  const end = close ? line.indexOf(close, col + 1) : -1;
  if (end < 0) return { text, col };
  lines[row] = line.slice(0, col + 1) + line.slice(end);
  return { text: lines.join("\n"), col: col + 1 };
}

function wrapThroughEnd(text: string, row: number, col: number) {
  const lines = splitLines(text);
  const line = lines[row] ?? "";
  const trimmed = line.trimEnd();
  lines[row] = `${trimmed.slice(0, col)}(${trimmed.slice(col)})${line.slice(trimmed.length)}`;
  return { text: lines.join("\n"), col };
}

function insertChar(text: string, row: number, col: number, ch: string) {
  const lines = splitLines(text);
  const line = lines[row] ?? "";
  lines[row] = line.slice(0, col) + ch + line.slice(col);
  return { text: lines.join("\n"), col: col + 1 };
}

export function makeEditScript(
  text: string,
  row: number,
  col: number,
  build: (api: {
    text: string;
    row: number;
    col: number;
    mode: Mode;
    cmdline: string;
    echo: string;
    tap: (
      key: string,
      hint: string,
      at?: {
        row?: number;
        col?: number;
        mode?: Mode;
        text?: string;
        cmdline?: string;
        echo?: string;
        typed?: boolean;
      },
    ) => void;
    type: (value: string) => void;
  }) => void,
  startMode: Mode = "NORMAL",
): EditScript {
  const frames: EditFrame[] = [];
  let state = { text, row, col, mode: startMode, cmdline: "", echo: "" };
  const tap = (
    keyName: string,
    hint: string,
    at?: {
      row?: number;
      col?: number;
      mode?: Mode;
      text?: string;
      cmdline?: string;
      echo?: string;
      typed?: boolean;
    },
  ) => {
    state = {
      text: at?.text ?? state.text,
      row: at?.row ?? state.row,
      col: at?.col ?? state.col,
      mode: at?.mode ?? state.mode,
      cmdline: at?.cmdline ?? state.cmdline,
      echo: at?.echo ?? state.echo,
    };
    frames.push({ key: keyName, hint, ...state, typed: at?.typed });
  };
  const type = (value: string) => {
    for (const ch of value) {
      const next = insertChar(state.text, state.row, state.col, ch);
      state = {
        text: next.text,
        row: state.row,
        col: next.col,
        mode: "INSERT",
        cmdline: "",
        echo: state.echo,
      };
      frames.push({
        key: ch,
        hint: `insert ${ch === " " ? "space" : ch}`,
        ...state,
        typed: true,
      });
    }
  };
  build({ ...state, tap, type });
  return { text, row, col, mode: startMode, frames, cmdline: "", echo: "" };
}

/** @deprecated use makeEditScript */
function editScript(
  text: string,
  row: number,
  col: number,
  build: Parameters<typeof makeEditScript>[3],
): EditScript {
  return makeEditScript(text, row, col, build);
}

const NAV_TEXT = [
  "def twoSum(nums, target):",
  "    seen = {}",
  "    for i, n in enumerate(nums):",
  "        need = target - n",
  "        if need in seen:",
  "            return [seen[need], i]",
  "    seen[n] = i",
].join("\n");

const MID_TEXT = [
  "def search(nums, target):",
  "    lo, hi = 0, len(nums) - 1",
  "    while lo <= hi:",
  "        mid = (lo + hi) // 2",
  "        if nums[mid] == target:",
  "            return mid",
].join("\n");

const INDENT_TEXT = [
  "def twoSum(nums, target):",
  "    seen = {}",
  "    for i, n in enumerate(nums):",
  "    need = target - n",
  "    if need in seen:",
  "        return [seen[need], i]",
].join("\n");

const WRAP_TEXT = [
  "def twoSum(nums, target):",
  "    for i, n in enumerate(nums):",
  "        need = target - n",
  "        if need in seen:",
  "            return seen[need], i",
].join("\n");

function navigateTwoSum(): EditScript {
  return editScript(NAV_TEXT, 0, 0, ({ tap }) => {
    let row = 0;
    let col = 0;
    const word = motionW(NAV_TEXT, row, col);
    row = word.row;
    col = word.col;
    tap("w", "w — start of the next word", { row, col });
    tap("f", "f — find the next character");
    const paren = findForward(NAV_TEXT, row, col, "(");
    row = paren.row;
    col = paren.col;
    tap("(", "f( — land on (", { row, col });
    const matched = matchBracket(NAV_TEXT, row, col);
    row = matched.row;
    col = matched.col;
    tap("%", "% — matching bracket", { row, col });
    const down = motionJ(NAV_TEXT, row, col, 1);
    row = down.row;
    col = down.col;
    tap("j", "j — down a line, same column", { row, col });
    col = 0;
    tap("0", "0 — column 0", { col });
    col = nonBlank(splitLines(NAV_TEXT)[row] ?? "");
    tap("^", "^ — first non-blank", { col });
    tap("f", "f — find");
    const brace = findForward(NAV_TEXT, row, col, "{");
    col = brace.col;
    tap("{", "f{ — land on {", { col });
    col = matchBracket(NAV_TEXT, row, col).col;
    tap("%", "% — matching brace", { col });
    tap("3", "3 — count for the next motion");
    const jumped = motionJ(NAV_TEXT, row, col, 3);
    row = jumped.row;
    col = jumped.col;
    tap("j", "3j — down 3 lines", { row, col });
    tap("f", "f — find");
    col = findForward(NAV_TEXT, row, col, ":").col;
    tap(":", "f: — land on the colon", { col });
    tap("g", "gg — first line");
    row = 0;
    col = nonBlank(splitLines(NAV_TEXT)[0] ?? "");
    tap("g", "gg — first non-blank of the file", { row, col });
    const lines = splitLines(NAV_TEXT);
    const last = lines.length - 1;
    row = last;
    col = nonBlank(lines[last] ?? "");
    tap("G", "G — last line, first non-blank", { row, col });
    col = Math.max(0, (lines[last]?.length ?? 1) - 1);
    tap("$", "$ — end of the line", { col });
  });
}

function fixMidpoint(): EditScript {
  const open = findForward(MID_TEXT, 3, 0, "(");
  return editScript(MID_TEXT, open.row, open.col, ({ tap, type }) => {
    tap("c", "c — change, then a motion or text object");
    tap("i", "i — inner text object");
    const cleared = changeInside(MID_TEXT, open.row, open.col);
    tap("(", "ci( — delete inside the parens and insert", { text: cleared.text, col: cleared.col, mode: "INSERT" });
    type("hi - lo");
    const col = cleared.col + "hi - lo".length - 1;
    tap("Escape", "Esc — back to normal, cursor on the last character", {
      text: insertText(cleared.text, open.row, cleared.col, "hi - lo"),
      col,
      mode: "NORMAL",
    });
  });
}

function insertText(text: string, row: number, col: number, value: string) {
  let next = text;
  let at = col;
  for (const ch of value) {
    const step = insertChar(next, row, at, ch);
    next = step.text;
    at = step.col;
  }
  return next;
}

function reindentLoop(): EditScript {
  return editScript(INDENT_TEXT, 0, 0, ({ tap }) => {
    tap("3", "3 — count");
    let row = 3;
    let col = 0;
    tap("j", "3j — down to the under-indented line", { row, col });
    col = nonBlank(splitLines(INDENT_TEXT)[row] ?? "");
    tap("^", "^ — first non-blank", { col });
    tap(">", ">> — shift the line right");
    let shifted = shiftLine(INDENT_TEXT, row);
    col = shifted.col;
    tap(">", ">> — one indent, cursor on the first non-blank", { text: shifted.text, col });
    const down1 = motionJ(shifted.text, row, col, 1);
    row = down1.row;
    col = down1.col;
    tap("j", "j — next line", { row, col });
    shifted = shiftLine(shifted.text, row);
    col = shifted.col;
    tap(".", ". — repeat the indent", { text: shifted.text, col });
    const down2 = motionJ(shifted.text, row, col, 1);
    row = down2.row;
    col = down2.col;
    tap("j", "j — next line", { row, col });
    shifted = shiftLine(shifted.text, row);
    tap(".", ". — repeat the indent", { text: shifted.text, col: shifted.col });
  });
}

function surroundExpression(): EditScript {
  const lines = splitLines(WRAP_TEXT);
  const row = lines.findIndex((line) => line.includes("target - n"));
  const col = (lines[row] ?? "").indexOf("target");
  return editScript(WRAP_TEXT, row, col, ({ tap }) => {
    tap("y", "ys — you surround");
    tap("s", "ys — surround");
    tap("$", "ys$ — from the cursor through the end of the line");
    const wrapped = wrapThroughEnd(WRAP_TEXT, row, col);
    tap(")", "ys$) — wrap that motion in parens", { text: wrapped.text, col: wrapped.col });
  });
}

export const DRILLS: Drill[] = [
  {
    id: "two-sum",
    title: "Two Sum",
    difficulty: "easy",
    insight: "One pass. Store value → index. Look up target − n.",
    complexity: "O(n) time · O(n) space",
    why: "The map turns the inner scan into O(1).",
    quiz: {
      q: "Why not sort and two-pointer this?",
      options: [
        "Sorting drops the original indexes unless you keep them",
        "Two pointers cannot find a complement",
        "A hash map is always faster",
      ],
      answer: 0,
    },
    tokens: flow([
      { level: 0, source: "def twoSum(nums, target):" },
      { level: 1, source: "seen = {}" },
      { level: 1, source: "for i, n in enumerate(nums):" },
      { level: 2, source: "need = target - n" },
      { level: 2, source: "if need in seen:" },
      { level: 3, source: "return [seen[need], i]" },
      { level: 1, source: "seen[n] = i" },
    ]),
  },
  {
    id: "parens",
    title: "Valid Parentheses",
    difficulty: "easy",
    insight: "Stack of openers. A closer must match the latest opener.",
    complexity: "O(n) time · O(n) space",
    why: "Nesting is last opened, first closed.",
    quiz: {
      q: "Closing bracket and the stack is empty?",
      options: ["Push it", "Return False", "Ignore it"],
      answer: 1,
    },
    tokens: flow([
      { level: 0, source: "def isValid(s):" },
      { level: 1, source: 'pairs = {")": "(", "]": "[", "}": "{"}' },
      { level: 1, source: "stack = []" },
      { level: 1, source: "for ch in s:" },
      { level: 2, source: "if ch in pairs:" },
      { level: 3, source: "if not stack or stack[-1] != pairs[ch]:" },
      { level: 4, source: "return False" },
      { level: 3, source: "stack.pop()" },
      { level: 2, source: "else:" },
      { level: 3, source: "stack.append(ch)" },
      { level: 1, source: "return not stack" },
    ]),
  },
  {
    id: "binary-search",
    title: "Binary Search",
    difficulty: "easy",
    insight: "Inclusive lo and hi. Drop the half that cannot hold the target.",
    complexity: "O(log n) time · O(1) space",
    why: "Halving a sorted range is log n.",
    quiz: {
      q: "Why lo + (hi − lo) // 2?",
      options: ["Avoids overflow in fixed-width ints", "Python requires it", "Makes the search stable"],
      answer: 0,
    },
    tokens: flow([
      { level: 0, source: "def search(nums, target):" },
      { level: 1, source: "lo, hi = 0, len(nums) - 1" },
      { level: 1, source: "while lo <= hi:" },
      { level: 2, source: "mid = lo + (hi - lo) // 2" },
      { level: 2, source: "if nums[mid] == target:" },
      { level: 3, source: "return mid" },
      { level: 2, source: "if nums[mid] < target:" },
      { level: 3, source: "lo = mid + 1" },
      { level: 2, source: "else:" },
      { level: 3, source: "hi = mid - 1" },
      { level: 1, source: "return -1" },
    ]),
  },
  {
    id: "reverse-list",
    title: "Reverse Linked List",
    difficulty: "easy",
    insight: "Rewire next to the previous node. Save the old successor first.",
    complexity: "O(n) time · O(1) space",
    why: "Three pointers. Recursion spends a frame per node.",
    quiz: {
      q: "What do you save before rewiring curr.next?",
      options: ["prev", "curr.next", "the original head"],
      answer: 1,
    },
    tokens: flow([
      {
        level: 0,
        source:
          "class ListNode:\n    def __init__(self, val=0, next=None):\n        self.val = val\n        self.next = next",
        cursorLevel: 2,
      },
      { level: 0, source: "def reverseList(head):" },
      { level: 1, source: "prev = None" },
      { level: 1, source: "curr = head" },
      { level: 1, source: "while curr:" },
      { level: 2, source: "nxt = curr.next" },
      { level: 2, source: "curr.next = prev" },
      { level: 2, source: "prev = curr" },
      { level: 2, source: "curr = nxt" },
      { level: 1, source: "return prev" },
    ]),
  },
  {
    id: "max-depth",
    title: "Maximum Depth of Binary Tree",
    difficulty: "easy",
    insight: "Depth is 1 + the deeper child. Empty tree is 0.",
    complexity: "O(n) time · O(h) space",
    why: "Every node once. The call stack is the height.",
    quiz: {
      q: "Depth of an empty tree?",
      options: ["1", "0", "undefined"],
      answer: 1,
    },
    tokens: flow([
      { level: 0, source: "def maxDepth(root):" },
      { level: 1, source: "if not root:" },
      { level: 2, source: "return 0" },
      { level: 1, source: "return 1 + max(maxDepth(root.left), maxDepth(root.right))" },
    ]),
  },
  {
    id: "stock",
    title: "Best Time to Buy and Sell Stock",
    difficulty: "easy",
    insight: "Best buy is the lowest price to the left of today.",
    complexity: "O(n) time · O(1) space",
    why: "Score today against the floor, then update the floor.",
    quiz: {
      q: "What do you update first each day?",
      options: ["Either order", "Profit, then the min", "Profit against the min so far, then the min"],
      answer: 2,
    },
    tokens: flow([
      { level: 0, source: "def maxProfit(prices):" },
      { level: 1, source: "min_price = prices[0]" },
      { level: 1, source: "best = 0" },
      { level: 1, source: "for p in prices:" },
      { level: 2, source: "best = max(best, p - min_price)" },
      { level: 2, source: "min_price = min(min_price, p)" },
      { level: 1, source: "return best" },
    ]),
  },
  {
    id: "navigate-two-sum",
    title: "Navigate Two Sum",
    difficulty: "edit",
    insight: "The function is already written. Move with w, f, %, counts, gg, and G. The cursor is where you are.",
    complexity: "motions",
    why: "% jumps to the match. G and gg honor the first non-blank. j keeps the column.",
    quiz: {
      q: "With startofline on, where does G land?",
      options: ["Column 0", "The first non-blank on the last line", "The last character of the file"],
      answer: 1,
    },
    tokens: [],
    edit: navigateTwoSum(),
  },
  {
    id: "fix-mid",
    title: "Fix the Midpoint",
    difficulty: "edit",
    insight: "The midpoint can overflow. ci( replaces only the inside of the parens.",
    complexity: "text objects",
    why: "ci( is one change. Retyping the whole line is the long way.",
    quiz: {
      q: "What does ci( delete?",
      options: ["The parentheses too", "Only the text inside the parentheses", "The rest of the line"],
      answer: 1,
    },
    tokens: [],
    edit: fixMidpoint(),
  },
  {
    id: "reindent-loop",
    title: "Reindent the Loop",
    difficulty: "edit",
    insight: "The for-body is one indent short. >> shifts a line. . repeats it.",
    complexity: "operators",
    why: "One indent, then . down the block. Don't retype the spaces.",
    quiz: {
      q: "What does . repeat?",
      options: ["The last motion only", "The last change", "The last search"],
      answer: 1,
    },
    tokens: [],
    edit: reindentLoop(),
  },
  {
    id: "surround-expression",
    title: "Surround the Expression",
    difficulty: "edit",
    insight: "Parentheses are missing around target - n. ys$) wraps from the cursor through the end of the line.",
    complexity: "surround",
    why: "Surround edits text that is already there. You don't retype the expression.",
    quiz: {
      q: "What motion does ys$) use?",
      options: ["The current word", "Through the end of the line", "The matching parenthesis"],
      answer: 1,
    },
    tokens: [],
    edit: surroundExpression(),
  },
];
