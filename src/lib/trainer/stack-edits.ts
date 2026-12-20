import type { Drill, Quiz } from "./drills";
import { makeEditScript } from "./drills";
import type { StackId } from "./stack-drills";

function editDrill(
  id: string,
  title: string,
  insight: string,
  complexity: string,
  why: string,
  edit: Drill["edit"],
  quiz?: Quiz,
): Drill {
  const frames = edit?.frames ?? [];
  const goal = frames.length ? frames[frames.length - 1]!.text : (edit?.text ?? "");
  return {
    id,
    title,
    difficulty: "edit",
    insight,
    complexity,
    why,
    quiz,
    tokens: [],
    lane: "edit",
    edit,
    target: goal || edit?.text,
  };
}

/** Shared sample buffers used by Vim / Emacs edit katas. */
export const SAMPLES: Partial<Record<StackId, string>> = {
  "cpp-qt": [
    "auto *btn = new QPushButton(tr(\"Run\"), this);",
    "connect(btn, &QPushButton::clicked, this, &MainWindow::onRun);",
    "layout->addWidget(btn);",
  ].join("\n"),
  "rust-tauri": [
    "#[tauri::command]",
    "fn apply_key(pos: usize, key: String) -> KeyResult {",
    "    drill_engine::apply_key(&STEPS, pos, &key)",
    "}",
  ].join("\n"),
  astro: ["---", 'const title = "Muscle Drill";', "---", "<h1>{title}</h1>"].join("\n"),
  nextjs: [
    "import { NextResponse } from \"next/server\";",
    "export function middleware(req: Request) {",
    "  const token = req.headers.get(\"authorization\");",
    "  if (!token) return NextResponse.redirect(new URL(\"/login\", req.url));",
    "  return NextResponse.next();",
    "}",
  ].join("\n"),
  "sveltekit-cf": [
    "import type { PageServerLoad } from \"./$types\";",
    "export const load: PageServerLoad = async () => {",
    "  return { title: \"Muscle Drill\", drills: await listDrills() };",
    "};",
  ].join("\n"),
  suckless: ["#define MODKEY Mod4Mask", "{ MODKEY, XK_p, spawn, {.v = dmenucmd } },"].join("\n"),
  forth: [": SQUARE ( n -- n^2 ) DUP * ;", ": CUBE ( n -- n^3 ) DUP SQUARE * ;"].join("\n"),
  nixos: [
    "{ config, pkgs, ... }: {",
    "  services.openssh.enable = true;",
    "  environment.systemPackages = with pkgs; [ git vim ];",
    "}",
  ].join("\n"),
  lisp: ["(defun drill-reset ()", '  "Reset the current muscle drill."', "  (interactive)", "  (setq drill-pos 0))"].join(
    "\n",
  ),
  mathematica: ["square[n_] := Module[{}, n^2]", "NestList[#^2 &, 2, 4]"].join("\n"),
  julia: ["area(r::Circle) = π * r.radius^2", "area(r::Rectangle) = r.width * r.height"].join("\n"),
  unix: [
    "#!/bin/sh",
    "set -eu",
    "count=$(wc -l < \"$1\")",
    "echo \"$count lines\"",
  ].join("\n"),
  python: [
    "def search(nums, target):",
    "    lo, hi = 0, len(nums) - 1",
    "    while lo <= hi:",
    "        mid = (lo + hi) // 2",
    "        if nums[mid] == target:",
    "            return mid",
  ].join("\n"),
};

function vimWordLineNav(text: string, id: string): Drill {
  const lines = text.split("\n");
  const w1 = Math.min(4, Math.max(1, (lines[0]?.search(/\s\S/) ?? 3) + 1));
  return editDrill(
    id,
    "Words, Lines, Ends",
    "Stay in normal. w / j / 0 / $ / ^ — the cursor is the point of the next change.",
    "vim motions",
    "Navigate before you type. Retyping a line because you were lost is the long way.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap("w", "w — next word", { col: w1 });
      tap("e", "e — end of word", { col: Math.min(w1 + 3, (lines[0]?.length ?? 1) - 1) });
      tap("0", "0 — first column", { col: 0 });
      tap("^", "^ — first non-blank", { col: Math.max(0, lines[0]?.search(/\S/) ?? 0) });
      tap("$", "$ — end of line", { col: Math.max(0, (lines[0]?.length ?? 1) - 1) });
      if (lines.length > 1) {
        tap("j", "j — down a line", { row: 1, col: Math.min(2, (lines[1]?.length ?? 1) - 1) });
        tap("0", "0 — column 0", { col: 0 });
      }
    }),
    {
      q: "What does ^ do that 0 does not?",
      options: ["Jump to the last line", "Land on the first non-blank", "Enter insert"],
      answer: 1,
    },
  );
}

function vimChangeInner(text: string, id: string, openCh: string, replacement: string): Drill {
  const lines = text.split("\n");
  let row = 0;
  let col = -1;
  for (let r = 0; r < lines.length; r++) {
    const at = lines[r]!.indexOf(openCh);
    if (at >= 0) {
      row = r;
      col = at;
      break;
    }
  }
  if (col < 0) return vimWordLineNav(text, id);
  const close = openCh === "(" ? ")" : openCh === "[" ? "]" : openCh === "{" ? "}" : openCh === '"' ? '"' : "'";
  const line = lines[row]!;
  const end = line.indexOf(close, col + 1);
  const cleared = end >= 0 ? line.slice(0, col + 1) + line.slice(end) : line;
  const nextLines = [...lines];
  nextLines[row] = cleared;
  const clearedText = nextLines.join("\n");
  let typed = clearedText;
  let at = col + 1;
  for (const ch of replacement) {
    const L = typed.split("\n");
    L[row] = (L[row] ?? "").slice(0, at) + ch + (L[row] ?? "").slice(at);
    typed = L.join("\n");
    at += 1;
  }
  return editDrill(
    id,
    `Change Inside ${openCh}${close}`,
    `ci${openCh} deletes only the inside, then insert. Don't retype the delimiters.`,
    "text objects",
    "Text objects keep structure. The change is the content, not the brackets.",
    makeEditScript(text, row, col, ({ tap, type }) => {
      tap("c", "c — change, then a text object");
      tap("i", "i — inner");
      tap(openCh, `ci${openCh} — clear inside, enter insert`, {
        text: clearedText,
        col: col + 1,
        mode: "INSERT",
      });
      type(replacement);
      tap("Escape", "Esc — back to normal", {
        text: typed,
        col: Math.max(col + 1, at - 1),
        mode: "NORMAL",
      });
    }),
    {
      q: `What does ci${openCh} leave behind?`,
      options: ["Nothing — the line is blank", `The ${openCh}${close} delimiters`, "The rest of the file"],
      answer: 1,
    },
  );
}

function vimDeleteYank(text: string, id: string): Drill {
  const lines = text.split("\n");
  const row = Math.min(1, lines.length - 1);
  const deleted = [...lines];
  const yanked = deleted.splice(row, 1)[0] ?? "";
  const afterDd = deleted.join("\n");
  const afterP = [...deleted.slice(0, row), yanked, ...deleted.slice(row)].join("\n");
  return editDrill(
    id,
    "Delete Line & Put",
    "dd yanks into the default register and deletes. p puts after the cursor line.",
    "operators",
    "Move lines with delete+put. Don't cut with the mouse.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap("j", "j — down to the line to cut", { row, col: 0 });
      tap("d", "d — delete, then a motion");
      tap("d", "dd — delete this line", { text: afterDd, row: Math.min(row, deleted.length - 1), col: 0 });
      tap("p", "p — put the line below", { text: afterP, row: Math.min(row + 1, afterP.split("\n").length - 1), col: 0 });
    }),
  );
}

function vimFindChar(text: string, id: string, ch: string): Drill {
  const line = text.split("\n")[0] ?? "";
  const at = line.indexOf(ch);
  const land = at < 0 ? 0 : at;
  return editDrill(
    id,
    `Find Character f${ch}`,
    `f${ch} jumps within the line. ; repeats forward.`,
    "f motions",
    "Horizontal search beats hammering h/l.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap("f", "f — find character forward on this line");
      tap(ch, `f${ch} — land on ${ch}`, { col: land });
      const again = line.indexOf(ch, land + 1);
      if (again >= 0) {
        tap(";", "; — repeat the last f", { col: again });
      }
      tap("0", "0 — back to start", { col: 0 });
    }),
  );
}

function emacsKillYank(text: string, id: string): Drill {
  const lines = text.split("\n");
  const row = Math.min(1, lines.length - 1);
  const line = lines[row] ?? "";
  const indent = line.match(/^\s*/)?.[0]?.length ?? 0;
  const killed = [...lines];
  killed[row] = line.slice(0, indent);
  const killedText = killed.join("\n");
  const restored = [...killed];
  restored[row] = line;
  return editDrill(
    id,
    "Kill Line & Yank",
    "C-k kills to end of line. C-y yanks the kill ring back.",
    "kill / yank",
    "Emacs editing is chorded: kill, move, yank — not retype.",
    makeEditScript(
      text,
      row,
      indent,
      ({ tap }) => {
        tap("Control+k", "C-k — kill to end of line", { text: killedText, col: indent });
        tap("Control+y", "C-y — yank kill ring", { text: restored.join("\n"), col: line.length });
      },
      "INSERT",
    ),
    {
      q: "Where does C-k kill to?",
      options: ["Start of buffer", "End of the current line", "End of the file"],
      answer: 1,
    },
  );
}

function emacsWordNav(text: string, id: string): Drill {
  const line = text.split("\n")[0] ?? "";
  const words: number[] = [];
  const re = /[A-Za-z0-9_]+/g;
  let m: RegExpExecArray | null;
  while ((m = re.exec(line))) words.push(m.index + m[0].length);
  const c1 = words[0] ?? Math.min(3, line.length);
  const c2 = words[1] ?? c1;
  return editDrill(
    id,
    "Word & Line Chords",
    "M-f / M-b move by word. C-a / C-e / C-n / C-p move by line.",
    "emacs motions",
    "Point moves; you stay in the chord vocabulary — no modal Esc.",
    makeEditScript(
      text,
      0,
      0,
      ({ tap }) => {
        tap("Alt+f", "M-f — forward word", { col: c1 });
        tap("Alt+f", "M-f — forward word", { col: c2 });
        tap("Control+e", "C-e — end of line", { col: line.length });
        tap("Control+a", "C-a — beginning of line", { col: 0 });
        if (text.split("\n").length > 1) {
          tap("Control+n", "C-n — next line", { row: 1, col: 0 });
          tap("Control+p", "C-p — previous line", { row: 0, col: 0 });
        }
        tap("Alt+b", "M-b — backward word", { col: 0 });
      },
      "INSERT",
    ),
  );
}

function emacsTranspose(text: string, id: string): Drill {
  const line = text.split("\n")[0] ?? "ab";
  const at = Math.min(1, line.length - 1);
  const swapped =
    line.length >= 2
      ? line.slice(0, at - 1) + line[at]! + line[at - 1]! + line.slice(at + 1)
      : line;
  const next = [swapped, ...text.split("\n").slice(1)].join("\n");
  return editDrill(
    id,
    "Transpose Characters",
    "C-t swaps the character before point with the one at point.",
    "transpose",
    "Fix typos in place. Don't backspace both characters.",
    makeEditScript(
      text,
      0,
      at,
      ({ tap }) => {
        tap("Control+t", "C-t — transpose chars around point", { text: next, col: Math.min(at + 1, swapped.length) });
      },
      "INSERT",
    ),
  );
}

function edPrint(lines: string[], from = 0, to = lines.length - 1) {
  return lines.slice(from, to + 1).join("\n");
}

function edNumbered(lines: string[], from = 0, to = lines.length - 1) {
  return lines
    .slice(from, to + 1)
    .map((l, i) => `${from + i + 1}\t${l}`)
    .join("\n");
}

function edAddressNav(text: string, id: string): Drill {
  const lines = text.split("\n");
  const last = Math.max(0, lines.length - 1);
  return editDrill(
    id,
    ",p  and  n",
    "Type ed commands, then Enter. `,p` prints; `n` numbers. ed stays silent otherwise.",
    "ed: ,p / n",
    "Syntax is address + command. `,` means 1,$ — the whole buffer.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap(",", "type , — address every line (1,$)", { cmdline: "," });
      tap("p", "type p — print", { cmdline: ",p" });
      tap("Enter", "Enter — run ,p", {
        cmdline: "",
        echo: edPrint(lines),
        row: last,
        col: 0,
      });
      tap("1", "type 1 — first line", { cmdline: "1" });
      tap(",", "type , — range start…", { cmdline: "1," });
      tap("$", "type $ — …through last line", { cmdline: "1,$" });
      tap("n", "type n — number and print", { cmdline: "1,$n" });
      tap("Enter", "Enter — run 1,$n", {
        cmdline: "",
        echo: edNumbered(lines),
        row: last,
        col: 0,
      });
    }),
    {
      q: "What does the ed command ,p do?",
      options: ["Paste from clipboard", "Print every line (address 1,$)", "Push to remote"],
      answer: 1,
    },
  );
}

function edDeleteLine(text: string, id: string): Drill {
  const lines = text.split("\n");
  const row = Math.min(1, Math.max(0, lines.length - 1));
  const addr = String(row + 1);
  const afterLines = [...lines.slice(0, row), ...lines.slice(row + 1)];
  const after = afterLines.join("\n");
  return editDrill(
    id,
    `${addr}d`,
    `Build the command \`${addr}d\` then Enter. ed deletes by line address — no visual selection.`,
    `ed: ${addr}d`,
    "Line ops are the unit of change. Addresses name what to delete.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap(addr, `type ${addr} — address line ${addr}`, { cmdline: addr, row, col: 0 });
      tap("d", "type d — delete", { cmdline: `${addr}d` });
      tap("Enter", `Enter — run ${addr}d`, {
        cmdline: "",
        text: after,
        row: Math.min(row, Math.max(0, afterLines.length - 1)),
        col: 0,
        echo: "",
      });
      tap(",", "type ,", { cmdline: "," });
      tap("p", "type p — print what's left", { cmdline: ",p" });
      tap("Enter", "Enter — run ,p", {
        cmdline: "",
        echo: edPrint(afterLines),
      });
    }),
  );
}

function edSubstitute(text: string, id: string): Drill {
  const lines = text.split("\n");
  const row = lines.findIndex((l) => /[A-Za-z_]{3,}/.test(l));
  const r = row < 0 ? 0 : row;
  const line = lines[r] ?? "";
  const m = line.match(/[A-Za-z_]{3,}/);
  const from = m?.[0] ?? "foo";
  const to = from.toUpperCase().slice(0, Math.min(from.length, 8));
  const cmd = `${r + 1}s/${from}/${to}/`;
  const nextLine = line.replace(from, to);
  const nextLines = [...lines.slice(0, r), nextLine, ...lines.slice(r + 1)];
  const next = nextLines.join("\n");
  return editDrill(
    id,
    cmd,
    `Type the full substitute \`${cmd}\` then Enter. Delimiters are part of the syntax.`,
    "ed: s///",
    "s/old/new/ is a command, not a find dialog.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      let built = "";
      for (const ch of cmd) {
        built += ch;
        tap(ch, `type ${ch} — building ${cmd}`, { cmdline: built, row: r, col: 0 });
      }
      tap("Enter", `Enter — run ${cmd}`, {
        cmdline: "",
        text: next,
        row: r,
        col: 0,
        echo: `${r + 1}\t${nextLine}`,
      });
    }),
  );
}

function edAppendLine(text: string, id: string): Drill {
  const lines = text.split("\n");
  const added = "note: patched";
  const nextLines = [...lines, added];
  const next = nextLines.join("\n");
  return editDrill(
    id,
    "$a",
    "Command `$a` then Enter opens input after the last line. A lone `.` ends input.",
    "ed: $a",
    "Input mode is temporary. Command mode is home. Dot alone terminates.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap("$", "type $ — last line", { cmdline: "$", row: Math.max(0, lines.length - 1), col: 0 });
      tap("a", "type a — append", { cmdline: "$a" });
      tap("Enter", "Enter — run $a; enter input mode", { cmdline: "", mode: "INSERT", echo: "" });
      let building = "";
      for (const ch of added) {
        building += ch;
        tap(ch, `input ${ch}`, {
          text: [...lines, building].join("\n"),
          row: lines.length,
          col: building.length,
          mode: "INSERT",
          cmdline: "",
          typed: true,
        });
      }
      tap("Enter", "Enter — commit input line", {
        text: next,
        row: lines.length,
        col: added.length,
        mode: "INSERT",
        cmdline: "",
      });
      tap(".", ". — terminate input (line with only a period)", {
        mode: "INSERT",
        cmdline: ".",
        text: next,
      });
      tap("Enter", "Enter — back to command mode", {
        mode: "NORMAL",
        cmdline: "",
        text: next,
        row: lines.length,
        col: 0,
        echo: "",
      });
      tap(",", "type ,", { cmdline: "," });
      tap("p", "type p", { cmdline: ",p" });
      tap("Enter", "Enter — run ,p", { cmdline: "", echo: edPrint(nextLines) });
    }),
  );
}

function edGlobalSub(text: string, id: string): Drill {
  const lines = text.split("\n");
  const word = (lines.join(" ").match(/[A-Za-z_]{3,}/) ?? ["the"])[0]!;
  const cmd = `g/${word}/s//X/g`;
  const nextLines = lines.map((l) => l.split(word).join("X"));
  return editDrill(
    id,
    cmd,
    `Global command \`${cmd}\`: on every matching line, substitute. Then Enter.`,
    "ed: g///",
    "g/re/cmd runs cmd on each match. Classic batch editing.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      let built = "";
      for (const ch of cmd) {
        built += ch;
        tap(ch, `type ${ch}`, { cmdline: built });
      }
      tap("Enter", `Enter — run ${cmd}`, {
        cmdline: "",
        text: nextLines.join("\n"),
        echo: edPrint(nextLines),
        row: Math.max(0, nextLines.length - 1),
        col: 0,
      });
    }),
  );
}

function vimEditsFor(stack: StackId, text: string): Drill[] {
  const drills = [
    vimWordLineNav(text, `${stack}-vim-nav`),
    vimFindChar(text, `${stack}-vim-find`, text.includes("(") ? "(" : text.includes("=") ? "=" : "a"),
    vimDeleteYank(text, `${stack}-vim-dd`),
  ];
  if (text.includes("(")) drills.push(vimChangeInner(text, `${stack}-vim-ci`, "(", "args"));
  else if (text.includes('"')) drills.push(vimChangeInner(text, `${stack}-vim-ci`, '"', "title"));
  return drills;
}

function emacsEditsFor(stack: StackId, text: string): Drill[] {
  return [
    emacsWordNav(text, `${stack}-emacs-nav`),
    emacsKillYank(text, `${stack}-emacs-kill`),
    emacsTranspose(text, `${stack}-emacs-transpose`),
  ];
}

function edEditsFor(stack: StackId, text: string): Drill[] {
  return [
    edAddressNav(text, `${stack}-ed-addr`),
    edDeleteLine(text, `${stack}-ed-del`),
    edSubstitute(text, `${stack}-ed-sub`),
    edAppendLine(text, `${stack}-ed-append`),
    edGlobalSub(text, `${stack}-ed-g`),
  ];
}

/** Starter Acme katas: B2 execute tag commands, B3 look, Edit in the tag. */
function acmePut(text: string, id: string, file: string): Drill {
  return editDrill(
    id,
    "B2 Put",
    "Middle-click (B2) the word Put in the tag to write the body to disk. Keyboard stand-in: 2.",
    "acme: B2 Put",
    "Acme executes by mouse. The tag holds commands; B2 runs the word under the pointer.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap("B2", `B2 on Put — write ${file}`, {
        cmdline: "Put",
        echo: `Put ${file}`,
        mode: "NORMAL",
      });
    }),
    {
      q: "In Acme, how do you run Put?",
      options: [":w in a command line", "Middle-click (B2) the word Put in the tag", "Click Save in a menu"],
      answer: 1,
    },
  );
}

function acmeGet(text: string, id: string, file: string): Drill {
  return editDrill(
    id,
    "B2 Get",
    "B2 on Get reloads the file into the body from disk.",
    "acme: B2 Get",
    "Get is the inverse of Put. Same habit: point at the tag word, middle-click.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap("B2", `B2 on Get — reload ${file}`, {
        cmdline: "Get",
        echo: `Get ${file}`,
        mode: "NORMAL",
      });
    }),
  );
}

function acmeEdit(text: string, id: string): Drill {
  const lines = text.split("\n");
  const word = (lines.join(" ").match(/[A-Za-z_]{3,}/) ?? ["foo"])[0]!;
  const cmd = `Edit s/${word}/X/`;
  const next = lines.map((l) => l.split(word).join("X")).join("\n");
  return editDrill(
    id,
    cmd,
    "Type an Edit command in the tag (sam syntax), then B2 the word Edit to run it.",
    "acme: Edit",
    "Acme’s structural edits come from sam. B2 executes; you don’t press Enter to run.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      let built = "";
      for (const ch of cmd) {
        built += ch;
        tap(ch, `tag: ${ch}`, { cmdline: built, mode: "INSERT", typed: true });
      }
      tap("B2", "B2 on Edit — run the sam command", {
        cmdline: "Edit",
        text: next,
        echo: cmd,
        mode: "NORMAL",
      });
    }),
  );
}

function acmeLook(text: string, id: string): Drill {
  const lines = text.split("\n");
  const word = (lines[0]?.match(/[A-Za-z_]{3,}/) ?? ["Look"])[0]!;
  return editDrill(
    id,
    "B3 Look",
    "Right-click (B3) a word to Look / plumb it. Keyboard stand-in: 3.",
    "acme: B3",
    "B3 searches or plumbs. Acme’s mouse buttons are the command vocabulary.",
    makeEditScript(text, 0, 0, ({ tap }) => {
      tap("B3", `B3 on “${word}” — Look / plumb`, {
        cmdline: "Look",
        echo: `Look ${word}`,
        mode: "NORMAL",
      });
    }),
  );
}

function acmeEditsFor(stack: StackId, text: string): Drill[] {
  const file = `${stack}.txt`;
  return [
    acmePut(text, `${stack}-acme-put`, file),
    acmeGet(text, `${stack}-acme-get`, file),
    acmeEdit(text, `${stack}-acme-edit`),
    acmeLook(text, `${stack}-acme-look`),
  ];
}

function buildFor(
  make: (stack: StackId, text: string) => Drill[],
): Partial<Record<StackId, Drill[]>> {
  const out: Partial<Record<StackId, Drill[]>> = {};
  for (const [id, text] of Object.entries(SAMPLES) as [StackId, string][]) {
    out[id] = make(id, text);
  }
  return out;
}

export const stackVimEdits: Partial<Record<StackId, Drill[]>> = buildFor(vimEditsFor);
export const stackEmacsEdits: Partial<Record<StackId, Drill[]>> = buildFor(emacsEditsFor);
export const stackEdEdits: Partial<Record<StackId, Drill[]>> = buildFor(edEditsFor);
export const stackAcmeEdits: Partial<Record<StackId, Drill[]>> = buildFor(acmeEditsFor);

