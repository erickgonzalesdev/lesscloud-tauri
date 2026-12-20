export type Snapshot = {
  hostname: string;
  uptime: string;
  load: string;
  cpus: number;
  memory: string;
  memory_pct: number;
  disk: string;
  disk_pct: number;
  disk_mount: string;
};

export type Overview = {
  host: Snapshot;
  running: number;
  known: number;
  mounts: number;
  interfaces: number;
};

export type AppStatus = {
  id: string;
  name: string;
  url: string;
  health: string;
  state: string;
  detail: string;
  check: string;
};

export type Mount = {
  path: string;
  fstype: string;
  used: string;
  size: string;
  avail: string;
  used_pct: number;
};

export type NetInterface = {
  name: string;
  state: string;
  addresses: string;
};

export type License = {
  enforced: boolean;
  allowed: boolean;
  mode: string;
  detail: string;
};

async function get<T>(path: string): Promise<T> {
  const response = await fetch(path);
  if (!response.ok) {
    throw new Error(`${response.status}`);
  }
  return response.json() as Promise<T>;
}

export const api = {
  license: () => get<License>("/api/license"),
  overview: () => get<Overview>("/api/overview"),
  apps: () => get<AppStatus[]>("/api/apps"),
  app: (id: string) => get<AppStatus>(`/api/apps/${id}`),
  storage: () => get<Mount[]>("/api/storage"),
  network: () => get<NetInterface[]>("/api/network"),
};

export function statusLine(host: Snapshot): string {
  const parts = [host.hostname];
  if (host.uptime) parts.push(`up ${host.uptime}`);
  if (host.load) parts.push(`load ${host.load}`);
  if (host.memory) parts.push(`memory ${host.memory}`);
  if (host.disk) parts.push(`disk ${host.disk}`);
  return parts.join(" · ");
}
