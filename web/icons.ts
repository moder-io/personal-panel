import {
  SlidersHorizontal, Activity, AppWindow, AudioLines, BatteryCharging, Bell, Cable, CircuitBoard,
  ClipboardList, Cpu, DatabaseBackup, HardDrive, LayoutDashboard, Link2,
  ListTree, MemoryStick, Monitor, Network, NotebookPen, PanelsTopLeft, Power,
  Repeat2, Settings2, ShieldCheck, TerminalSquare, Thermometer, Zap,
} from 'lucide-react';
import type { Page, Widget } from './types';

export const icons: Record<Page | Widget, typeof Cpu> = {
  center: SlidersHorizontal, dashboard: LayoutDashboard, hardware: CircuitBoard, processes: Activity,
  storage: HardDrive, network: Network, displays: Monitor, sound: AudioLines,
  applications: AppWindow, services: ListTree, desktop: PanelsTopLeft, energy: Zap,
  security: ShieldCheck, peripherals: Cable, diagnostics: ClipboardList,
  terminal: TerminalSquare, backups: DatabaseBackup, settings: Settings2,
  cpu: Cpu, memory: MemoryStick, gpu: CircuitBoard, swap: Repeat2, disk: HardDrive,
  system: Monitor, battery: BatteryCharging, sensors: Thermometer, alerts: Bell,
  actions: Power, links: Link2, notes: NotebookPen, tasks: ClipboardList,
};
