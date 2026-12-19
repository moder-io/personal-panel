import type { Language, Page, Widget } from './types';

const spanish: Record<Page | Widget, string> = {
  dashboard: 'Resumen', hardware: 'Hardware', processes: 'Procesos', storage: 'Almacenamiento',
  network: 'Red', displays: 'Pantallas', sound: 'Sonido', applications: 'Aplicaciones',
  services: 'Servicios y arranque', desktop: 'Escritorio', energy: 'Energía', security: 'Seguridad',
  peripherals: 'Periféricos', diagnostics: 'Diagnóstico', settings: 'Ajustes', terminal: 'Terminal', center: 'Centro de control', backups: 'Copias de seguridad', cpu: 'Procesador',
  memory: 'Memoria', gpu: 'GPU', swap: 'Intercambio', disk: 'Almacenamiento', system: 'Sistema',
  battery: 'Batería', sensors: 'Sensores', alerts: 'Alertas', actions: 'Acciones rápidas',
  links: 'Accesos rápidos', notes: 'Notas', tasks: 'Tareas',
};
const english: typeof spanish = {
  dashboard: 'Overview', hardware: 'Hardware', processes: 'Processes', storage: 'Storage',
  network: 'Network', displays: 'Displays', sound: 'Sound', applications: 'Applications',
  services: 'Services and startup', desktop: 'Desktop', energy: 'Energy', security: 'Security',
  peripherals: 'Peripherals', diagnostics: 'Diagnostics', settings: 'Settings', terminal: 'Terminal', center: 'Control center', backups: 'Backups', cpu: 'CPU',
  memory: 'Memory', gpu: 'GPU', swap: 'Swap', disk: 'Storage', system: 'System',
  battery: 'Battery', sensors: 'Sensors', alerts: 'Alerts', actions: 'Quick actions',
  links: 'Quick links', notes: 'Notes', tasks: 'Tasks',
};
export function names(language: Language) { return language === 'es' ? spanish : english; }
export function bytes(value: number | null | undefined, lang: Language, rate = false) {
  if (value == null) return '—';
  const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB'];
  const unit = Math.min(units.length - 1, Math.max(0, Math.floor(Math.log(Math.max(1, value)) / Math.log(1024))));
  return `${new Intl.NumberFormat(lang, {maximumFractionDigits: 1}).format(value / 1024 ** unit)} ${units[unit]}${rate ? '/s' : ''}`;
}
export function percent(value: number | null | undefined, lang: Language) {
  return value == null ? '—' : new Intl.NumberFormat(lang, {style: 'percent', maximumFractionDigits: 1}).format(value / 100);
}
