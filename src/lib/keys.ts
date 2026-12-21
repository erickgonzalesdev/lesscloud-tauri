export type Mode = "normal" | "insert" | "command" | "hint";

export type CommandValue = {
  name: string;
  desc: string;
};

export type Command = {
  name: string;
  desc: string;
  aliases?: string[];
  values?: CommandValue[];
};

export type KeyBinding = {
  key: string;
  command: string;
  prefix: boolean;
};

export const defaultBindings: KeyBinding[] = [
  { key: "o", command: "launch", prefix: true },
  { key: "s", command: "start", prefix: true },
  { key: "x", command: "stop", prefix: true },
  { key: "r", command: "restart", prefix: true },
];

export function findBinding(key: string, bindings: KeyBinding[] = defaultBindings): KeyBinding | undefined {
  return bindings.find((binding) => binding.key === key);
}

type AppKeys = (event: KeyboardEvent, mode: Mode) => boolean;
type AppCommand = (line: string) => string | void | Promise<string | void>;

let appKeys: AppKeys | null = null;
let appCommand: AppCommand | null = null;

export function setAppKeys(next: AppKeys | null) {
  appKeys = next;
}

export function currentAppKeys(): AppKeys | null {
  return appKeys;
}

export function setAppCommand(next: AppCommand | null) {
  appCommand = next;
}

export function currentAppCommand(): AppCommand | null {
  return appCommand;
}

export function typingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || target.isContentEditable;
}

export function navItems(): HTMLElement[] {
  const root = document.getElementById("content") ?? document;
  return [...root.querySelectorAll<HTMLElement>("[data-nav]")].filter((el) => {
    const rect = el.getBoundingClientRect();
    return rect.width > 0 && rect.height > 0;
  });
}

export function moveNav(delta: number) {
  const items = navItems();
  if (!items.length) return;
  const active = document.activeElement instanceof HTMLElement ? document.activeElement.closest<HTMLElement>("[data-nav]") : null;
  const index = active ? items.indexOf(active) : -1;
  const next = items[Math.max(0, Math.min(items.length - 1, (index < 0 ? 0 : index) + delta))];
  next?.focus();
  next?.scrollIntoView({ block: "nearest" });
}

export function jumpNav(where: "first" | "last") {
  const items = navItems();
  const next = where === "first" ? items[0] : items[items.length - 1];
  next?.focus();
  next?.scrollIntoView({ block: "nearest" });
}

export function followNav() {
  const active = document.activeElement;
  if (active instanceof HTMLElement) {
    const row = active.closest<HTMLElement>("[data-nav]");
    if (row) {
      row.click();
      const link = row.matches("a,button") ? row : row.querySelector<HTMLElement>("a,button");
      if (link && link !== row) link.click();
    }
  }
}

export function hintTargets(): { el: HTMLElement; label: string }[] {
  const nodes = [...document.querySelectorAll<HTMLElement>("a, button, [data-nav], input, textarea")].filter((el) => {
    const rect = el.getBoundingClientRect();
    return rect.width > 0 && rect.height > 0 && !el.closest("[hidden]") && !el.closest(".cmdline");
  });
  const alphabet = "asdfghjkl";
  return nodes.slice(0, alphabet.length ** 2).map((el, index) => {
    const wide = nodes.length > alphabet.length;
    const a = wide ? alphabet[Math.floor(index / alphabet.length)] : "";
    const b = alphabet[index % alphabet.length];
    return { el, label: `${a}${b}` };
  });
}

function commandText(query: string): string {
  return query.replace(/^:/, "");
}

export function commandHead(query: string): string {
  return commandText(query).trim().split(/\s+/)[0]?.toLowerCase() ?? "";
}

export function argumentText(query: string): string | null {
  const text = commandText(query);
  if (!/\s/.test(text)) return null;
  return text.replace(/^\s*\S+\s+/, "");
}

export function prefixCommand(commands: Command[], query: string): Command | undefined {
  if (argumentText(query) === null) return undefined;
  const head = commandHead(query);
  if (!head) return undefined;
  return commands.find(
    (command) =>
      Boolean(command.values?.length) &&
      (command.name === head || command.aliases?.some((alias) => alias === head)),
  );
}

export function matchCommand(commands: Command[], query: string, limit = 12): Command[] {
  const prefix = prefixCommand(commands, query);
  if (prefix?.values) {
    const typed = (argumentText(query) ?? "").trim().toLowerCase();
    const values = typed
      ? prefix.values.filter((value) => value.name.toLowerCase().startsWith(typed))
      : prefix.values;
    return values.map((value) => ({ name: value.name, desc: value.desc }));
  }
  const head = commandHead(query);
  const matched = !head
    ? commands
    : commands.filter((command) => command.name.startsWith(head) || command.aliases?.some((alias) => alias.startsWith(head)));
  return limit > 0 ? matched.slice(0, limit) : matched;
}
