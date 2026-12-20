import type { Drill, EditorId } from "./drills";
import { DRILLS as PYTHON_VIM_DRILLS, writeDrill, makeEditScript } from "./drills";
import { stackWriteRows, type StackId } from "./stack-drills";
import {
  stackVimEdits,
  stackEmacsEdits,
  stackEdEdits,
  stackAcmeEdits,
  SAMPLES,
} from "./stack-edits";

export type { StackId };

export type StackMeta = {
  id: StackId;
  label: string;
  lang: string;
  blurb: string;
};

export const EDITORS: { id: EditorId; label: string; hint: string; vocabulary: string }[] = [
  {
    id: "vim",
    label: "Vim",
    hint: "normal · insert · motions",
    vocabulary: "Esc, hjkl, w/e/b, f/t, ci(/diw, dd/yy/p, o/O, >/., surround",
  },
  {
    id: "emacs",
    label: "Emacs",
    hint: "chords · M- · C-",
    vocabulary: "C-f/b/n/p, M-f/b, C-a/e, C-k/y, C-t, C-j, C-d/t indent, M-d",
  },
  {
    id: "ed",
    label: "ed",
    hint: "line editor · command · input",
    vocabulary: "a i c · . · 1,$n · ,p · Nd · s/old/new/ · g/re/s//rep/ · w q",
  },
  {
    id: "acme",
    label: "Acme",
    hint: "mouse · tag · body",
    vocabulary: "B2 execute · B3 look · Put Get · Edit s/// · snarf chord (later)",
  },
];

export const STACKS: StackMeta[] = [
  { id: "python", label: "Python / LeetCode", lang: "python", blurb: "Skeletons + editor edit katas" },
  { id: "cpp-qt", label: "C++ / Qt", lang: "cpp", blurb: "Widgets, signals — build a windowed app" },
  { id: "rust-tauri", label: "Rust + Tauri + React", lang: "rust", blurb: "Commands, invoke — build the hybrid app" },
  { id: "astro", label: "Astro", lang: "astro", blurb: "Islands + content — build a site" },
  {
    id: "nextjs",
    label: "Next.js + Vercel",
    lang: "tsx",
    blurb: "App Router, middleware, KV, OG — ship on Vercel",
  },
  {
    id: "sveltekit-cf",
    label: "SvelteKit + Cloudflare",
    lang: "svelte",
    blurb: "Kit routes + Workers, KV bindings, wrangler",
  },
  { id: "suckless", label: "Plan 9 / Suckless", lang: "c", blurb: "config.h, mk, tiny C filters" },
  { id: "forth", label: "Forth / DuskOS", lang: "forth", blurb: "Colon defs — build a word dictionary" },
  { id: "nixos", label: "NixOS", lang: "nix", blurb: "Flakes + modules — package the app" },
  { id: "lisp", label: "Lisp / Elisp", lang: "elisp", blurb: "Commands — build a major mode" },
  { id: "mathematica", label: "Mathematica", lang: "wl", blurb: "Packages + Manipulate notebooks" },
  { id: "julia", label: "Julia", lang: "julia", blurb: "Dispatch — build a module + REPL" },
  {
    id: "unix",
    label: "Unix philosophy",
    lang: "sh",
    blurb: "Pipes, sed, awk, make — small tools (any editor)",
  },
];

const STORE_PREF_EDITOR = "muscle-drill-editor";
const STORE_PREF_STACK = "muscle-drill-stack";

export function loadEditorPref(): EditorId {
  if (typeof window === "undefined") return "vim";
  try {
    const v = localStorage.getItem(STORE_PREF_EDITOR);
    if (v === "emacs" || v === "ed" || v === "vim" || v === "acme") return v;
    return "vim";
  } catch {
    return "vim";
  }
}

export function saveEditorPref(editor: EditorId) {
  try {
    localStorage.setItem(STORE_PREF_EDITOR, editor);
  } catch {
    /* ignore */
  }
}

export function loadStackPref(): StackId {
  if (typeof window === "undefined") return "python";
  try {
    let v = localStorage.getItem(STORE_PREF_STACK);
    if (v === "unix-ed") v = "unix";
    return STACKS.some((s) => s.id === v) ? (v as StackId) : "python";
  } catch {
    return "python";
  }
}

export function saveStackPref(stack: StackId) {
  try {
    localStorage.setItem(STORE_PREF_STACK, stack);
  } catch {
    /* ignore */
  }
}

export function clearKey(editor: EditorId, stack: StackId, drillId: string) {
  return `${editor}:${stack}:${drillId}`;
}

const PYTHON_WRITE_SOURCES: {
  id: string;
  title: string;
  difficulty: string;
  insight: string;
  complexity: string;
  why: string;
  quiz?: Drill["quiz"];
  rows: { level: number; source: string; cursorLevel?: number }[];
}[] = [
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
    rows: [
      { level: 0, source: "def twoSum(nums, target):" },
      { level: 1, source: "seen = {}" },
      { level: 1, source: "for i, n in enumerate(nums):" },
      { level: 2, source: "need = target - n" },
      { level: 2, source: "if need in seen:" },
      { level: 3, source: "return [seen[need], i]" },
      { level: 1, source: "seen[n] = i" },
    ],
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
    rows: [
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
    ],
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
    rows: [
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
    ],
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
    rows: [
      { level: 0, source: "def reverseList(head):" },
      { level: 1, source: "prev = None" },
      { level: 1, source: "curr = head" },
      { level: 1, source: "while curr:" },
      { level: 2, source: "nxt = curr.next" },
      { level: 2, source: "curr.next = prev" },
      { level: 2, source: "prev = curr" },
      { level: 2, source: "curr = nxt" },
      { level: 1, source: "return prev" },
    ],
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
    rows: [
      { level: 0, source: "def maxDepth(root):" },
      { level: 1, source: "if not root:" },
      { level: 2, source: "return 0" },
      { level: 1, source: "return 1 + max(maxDepth(root.left), maxDepth(root.right))" },
    ],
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
    rows: [
      { level: 0, source: "def maxProfit(prices):" },
      { level: 1, source: "min_price = prices[0]" },
      { level: 1, source: "best = 0" },
      { level: 1, source: "for p in prices:" },
      { level: 2, source: "best = max(best, p - min_price)" },
      { level: 2, source: "min_price = min(min_price, p)" },
      { level: 1, source: "return best" },
    ],
  },
  {
    id: "python-app-cli",
    title: "Build: CLI entry",
    difficulty: "build",
    insight: "argparse + main. A script you can pipe into is an app.",
    complexity: "app shell",
    why: "Ship a CLI before a framework.",
    rows: [
      { level: 0, source: "def main():" },
      { level: 1, source: "import argparse" },
      { level: 1, source: "p = argparse.ArgumentParser()" },
      { level: 1, source: "p.add_argument(\"path\")" },
      { level: 1, source: "args = p.parse_args()" },
      { level: 1, source: "run_drill(args.path)" },
      { level: 0, source: "if __name__ == \"__main__\":" },
      { level: 1, source: "main()" },
    ],
  },
  {
    id: "python-app-engine",
    title: "Build: drill engine",
    difficulty: "build",
    insight: "Pure function: steps + pos + key → next pos.",
    complexity: "app core",
    why: "UI and engine stay separable.",
    rows: [
      { level: 0, source: "def apply_key(steps, pos, key):" },
      { level: 1, source: "if pos >= len(steps):" },
      { level: 2, source: "return pos" },
      { level: 1, source: "if steps[pos] == key:" },
      { level: 2, source: "return pos + 1" },
      { level: 1, source: "return pos" },
    ],
  },
];

function pythonWrites(editor: EditorId): Drill[] {
  return PYTHON_WRITE_SOURCES.map((b) =>
    writeDrill(
      {
        id: b.id,
        title: b.title,
        difficulty: b.difficulty,
        insight: b.insight,
        complexity: b.complexity,
        why: b.why,
        quiz: b.quiz,
        lang: "python",
        lane: b.difficulty === "build" ? "build" : "write",
      },
      b.rows,
      editor,
    ),
  );
}

function pythonVimEdits(): Drill[] {
  return PYTHON_VIM_DRILLS.filter((d) => d.edit).map((d) => {
    const frames = d.edit?.frames ?? [];
    const goal = frames.length ? frames[frames.length - 1]!.text : (d.edit?.text ?? "");
    return {
      ...d,
      lane: "edit" as const,
      lang: "python",
      target: d.target ?? (goal || d.edit?.text),
    };
  });
}

function withEditTarget(d: Drill): Drill {
  if (d.target || !d.edit) return d;
  const frames = d.edit.frames;
  const goal = frames.length ? frames[frames.length - 1]!.text : d.edit.text;
  return { ...d, target: goal || d.edit.text };
}

function pythonEmacsEdits(): Drill[] {
  const text = SAMPLES.python!;
  const lines = text.split("\n");
  const local: Drill[] = [
    {
      id: "emacs-kill-mid",
      title: "Kill & Rewrite Mid",
      difficulty: "edit",
      insight: "C-k kills the rest of the line. Type the overflow-safe mid.",
      complexity: "kill / yank",
      why: "Emacs editing is chorded: kill, then type the replacement.",
      lang: "python",
      lane: "edit",
      tokens: [],
      edit: makeEditScript(
        text,
        3,
        8,
        ({ tap, type }) => {
          tap("Control+k", "C-k — kill to end of line", {
            text: lines.map((line, i) => (i === 3 ? "        " : line)).join("\n"),
            col: 8,
          });
          type("lo + (hi - lo) // 2");
        },
        "INSERT",
      ),
      quiz: {
        q: "What does C-k do at mid-line?",
        options: ["Kill the whole buffer", "Kill from point to end of line", "Copy the line"],
        answer: 1,
      },
    },
    {
      id: "emacs-word-nav",
      title: "Word & Line Motions",
      difficulty: "edit",
      insight: "M-f / C-n / C-a / C-e move without leaving the buffer focused.",
      complexity: "motions",
      why: "Point moves; you stay in the editing chord vocabulary.",
      lang: "python",
      lane: "edit",
      tokens: [],
      edit: makeEditScript(
        text,
        0,
        0,
        ({ tap }) => {
          tap("Alt+f", "M-f — forward word", { col: 3 });
          tap("Alt+f", "M-f — forward word", { col: 9 });
          tap("Control+e", "C-e — end of line", { col: lines[0]!.length });
          tap("Control+a", "C-a — beginning of line", { col: 0 });
          tap("Control+n", "C-n — next line", { row: 1, col: 0 });
          tap("Control+p", "C-p — previous line", { row: 0, col: 0 });
          tap("Alt+d", "M-d — kill word forward", {
            text: ["def (nums, target):", ...lines.slice(1)].join("\n"),
            col: 4,
          });
          tap("Control+y", "C-y — yank the killed word back", { text, col: 4 + "twoSum".length });
        },
        "INSERT",
      ),
    },
    {
      id: "emacs-mark-kill-region",
      title: "Mark & Kill Region",
      difficulty: "edit",
      insight: "C-SPC sets mark. C-f extends. C-w kills the region.",
      complexity: "mark / region",
      why: "Regions replace shift-select habits.",
      lang: "python",
      lane: "edit",
      tokens: [],
      edit: makeEditScript(
        text,
        0,
        4,
        ({ tap }) => {
          tap("Control+@", "C-SPC / C-@ — set mark", { col: 4 });
          tap("Control+f", "C-f — extend region", { col: 5 });
          tap("Control+f", "C-f — extend region", { col: 6 });
          tap("Control+f", "C-f — extend region", { col: 7 });
          tap("Control+f", "C-f — extend region", { col: 8 });
          tap("Control+f", "C-f — extend region", { col: 9 });
          tap("Control+f", "C-f — extend region", { col: 10 });
          tap("Control+w", "C-w — kill region", {
            text: ["def (nums, target):", ...lines.slice(1)].join("\n"),
            col: 4,
          });
        },
        "INSERT",
      ),
    },
  ];
  return [
    ...local,
    ...(stackEmacsEdits.python ?? []).filter((d) => d.id !== "python-emacs-nav"),
  ].map(withEditTarget);
}

function editsFor(editor: EditorId, stack: StackId): Drill[] {
  if (editor === "vim") {
    return stack === "python" ? pythonVimEdits() : (stackVimEdits[stack] ?? []);
  }
  if (editor === "emacs") {
    return stack === "python" ? pythonEmacsEdits() : (stackEmacsEdits[stack] ?? []);
  }
  if (editor === "acme") {
    return stackAcmeEdits[stack] ?? stackAcmeEdits.python ?? [];
  }
  return stackEdEdits[stack] ?? stackEdEdits.python ?? [];
}

export function drillsFor(editor: EditorId, stack: StackId): Drill[] {
  const lang = STACKS.find((s) => s.id === stack)?.lang ?? stack;

  if (stack === "python") {
    const writes = pythonWrites(editor);
    const edits = editsFor(editor, stack).map((d) => ({ ...d, lang, lane: "edit" as const }));
    return [...writes, ...edits];
  }

  const specs = stackWriteRows[stack] ?? [];
  const writes = specs.map((spec) =>
    writeDrill(
      {
        id: spec.id,
        title: spec.title,
        difficulty: spec.difficulty,
        insight: spec.insight,
        complexity: spec.complexity,
        why: spec.why,
        quiz: spec.quiz,
        lang,
        lane: spec.lane ?? (spec.difficulty === "build" ? "build" : "write"),
      },
      spec.rows,
      editor,
    ),
  );
  const edits = editsFor(editor, stack).map((d) => ({ ...d, lang, lane: "edit" as const }));
  return [...writes, ...edits];
}

export function stackMeta(id: StackId): StackMeta {
  return STACKS.find((s) => s.id === id) ?? STACKS[0]!;
}

export function editorMeta(id: EditorId) {
  return EDITORS.find((e) => e.id === id) ?? EDITORS[0]!;
}
