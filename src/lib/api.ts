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
  cpu_pct: number | null;
  links: { name: string; rx: string; tx: string }[];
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

export type Engine = {
  kind: string;
  detail: string;
  socket: string;
};

export type ServiceStatus = {
  id: string;
  name: string;
  image: string;
  command: string[];
  env: Record<string, string>;
  ports: { host: number; container: number }[];
  volumes: { name: string; target: string }[];
  health: string;
  desired: string;
  catalog: boolean;
  path: string;
  state: string;
  detail: string;
  engine: string;
  container: string;
};

export type ContainerRow = {
  id: string;
  name: string;
  image: string;
  state: string;
  status: string;
  ports: string;
};

export type ImageRow = { id: string; tags: string; size: string };
export type VolumeRow = { name: string; driver: string; mount: string };

async function get<T>(path: string): Promise<T> {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`${response.status}`);
  return response.json() as Promise<T>;
}

async function send<T>(path: string, method: string, body?: unknown): Promise<T> {
  const response = await fetch(path, {
    method,
    headers: body ? { "Content-Type": "application/json" } : undefined,
    body: body ? JSON.stringify(body) : undefined,
  });
  if (!response.ok) throw new Error(await response.text());
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}

export const api = {
  license: () => get<License>("/api/license"),
  overview: () => get<Overview>("/api/overview"),
  apps: () => get<AppStatus[]>("/api/apps"),
  app: (id: string) => get<AppStatus>(`/api/apps/${id}`),
  storage: () => get<Mount[]>("/api/storage"),
  network: () => get<NetInterface[]>("/api/network"),
  engine: () => get<Engine>("/api/engine"),
  services: () => get<ServiceStatus[]>("/api/services"),
  service: (id: string) => get<ServiceStatus>(`/api/services/${id}`),
  deploy: (body: Record<string, unknown>) => send<ServiceStatus>("/api/services", "POST", body),
  start: (id: string) => send<ServiceStatus>(`/api/services/${id}/start`, "POST"),
  stop: (id: string) => send<ServiceStatus>(`/api/services/${id}/stop`, "POST"),
  restart: (id: string) => send<ServiceStatus>(`/api/services/${id}/restart`, "POST"),
  remove: (id: string) => send<void>(`/api/services/${id}`, "DELETE"),
  logs: (id: string) => get<{ logs: string }>(`/api/services/${id}/logs`),
  compose: (id: string) => get<{ compose: string }>(`/api/services/${id}/compose`),
  containers: () => get<ContainerRow[]>("/api/containers"),
  images: () => get<ImageRow[]>("/api/images"),
  pull: (image: string) => send<{ detail: string }>("/api/images/pull", "POST", { image }),
  volumes: () => get<VolumeRow[]>("/api/volumes"),
  host: () => get<{ kind: string; id?: string; path?: string }>("/api/host"),
  launch: async (id: string) => {
    const response = await fetch(`/api/services/${id}/launch`);
    const text = await response.text();
    if (!response.ok) throw new Error(text || `${id} is stopped`);
    return JSON.parse(text) as { url: string };
  },
  install: (id: string) => send<ServiceStatus>("/api/services/install", "POST", { id }),
};

export function statusLine(host: Snapshot): string {
  const parts = [host.hostname];
  if (host.uptime) parts.push(`up ${host.uptime}`);
  if (host.load) parts.push(`load ${host.load}`);
  if (host.memory) parts.push(`mem ${host.memory}`);
  if (host.disk) parts.push(`disk ${host.disk}`);
  return parts.join(" · ");
}
