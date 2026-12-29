export const widgets = ['cpu', 'memory', 'gpu', 'swap', 'disk', 'system', 'battery', 'network', 'sensors', 'alerts', 'actions', 'links', 'notes', 'tasks'] as const;
export type Widget = typeof widgets[number];
export const modules = ['storage', 'network', 'displays', 'sound', 'applications', 'services', 'desktop', 'energy', 'security', 'peripherals', 'diagnostics'] as const;
export type SystemModule = typeof modules[number];
export type Page = 'dashboard' | 'hardware' | 'processes' | SystemModule | 'settings' | 'terminal' | 'backups' | 'center';
export type Language = 'es' | 'en';
export type Theme = 'dark' | 'light' | 'system';

export interface Config {
  title: string;
  language: Language;
  theme: Theme;
  accent: string;
  refreshSeconds: number;
  widgets: Widget[];
  disks: string[];
  links: {name: string; url: string; group: string}[];
}

export interface Task { text: string; done: boolean; starred?: boolean; due?: string }
export interface Profile {config: Config | null; notes: string; tasks: Task[]; hideTray: boolean; notifications: boolean}
export interface StartupIssues {config: string | null; profile: string | null}
export interface Bootstrap {profile: Profile; config: Config; issues?: StartupIssues}
export type Signal = 'terminate' | 'pause' | 'resume';
export interface Process {
  pid: number; parent: number; name: string; state: string; start: number; uid: number;
  cpu: number | null; ram: number | null; readRate: number | null; writeRate: number | null;
  nice: number; affinity: string | null; actionable: boolean;
}
interface Usage {total: number; used: number; percent: number}
export interface Sensor {device: string; sensor: string; value: number; unit: string}
export interface Gpu {card: string; vendor: string | null; device: string | null; driver: string | null; percent: number | null; memoryUsed: number | null; memoryTotal: number | null}
export interface Snapshot {
  cpu?: number | null;
  memory?: Usage | null;
  swap?: Usage | null;
  gpu?: Gpu[];
  disk?: {path: string; usage: Usage | null}[];
  system?: {hostname: string | null; distro: string | null; kernel: string | null; desktop: string | null; session: string | null; uptime: number | null};
  battery?: {name: string; percent: number | null; status: string | null}[];
  network?: {download: number | null; upload: number | null};
  sensors?: Sensor[];
  alerts?: ('memoryHigh' | 'batteryLow')[];
}
