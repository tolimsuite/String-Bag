import type { MessageKey } from '@/locales';

export interface VendorVersions {
  nest: string;
  nest_kcp_impl: string;
  nest_msquic_impl: string;
  nest_netfast_impl: string;
  trochilus: string;
  brynet: string;
  xtcp: string;
  queen: string;
}

export interface SystemInfo {
  app_version: string;
  platform: string;
  platform_supported: boolean;
  vendor: VendorVersions;
}

export type RuntimeState =
  | { status: 'loading' }
  | { status: 'ready'; info: SystemInfo }
  | { status: 'unavailable'; message: string };

export interface BackendModuleItem {
  name: string;
  count: number;
  descKey: MessageKey;
}

export const STACKS = [
  'Umi Max 4',
  'Ant Design 6',
  'Pro Components 3',
  'React 19',
  'TypeScript',
  'Tauri 2',
  'Bun',
];

export const BACKEND_MODULES: BackendModuleItem[] = [
  { name: 'system', count: 1, descKey: 'pages.home.modules.system.desc' },
  { name: 'vendor', count: 12, descKey: 'pages.home.modules.vendor.desc' },
  { name: 'tuning', count: 7, descKey: 'pages.home.modules.tuning.desc' },
  { name: 'diagnostics', count: 5, descKey: 'pages.home.modules.diagnostics.desc' },
  { name: 'algorithm', count: 8, descKey: 'pages.home.modules.algorithm.desc' },
  { name: 'qos', count: 5, descKey: 'pages.home.modules.qos.desc' },
  { name: 'data', count: 4, descKey: 'pages.home.modules.data.desc' },
  { name: 'network', count: 14, descKey: 'pages.home.modules.network.desc' },
  { name: 'kcp', count: 1, descKey: 'pages.home.modules.kcp.desc' },
  { name: 'transport', count: 1, descKey: 'pages.home.modules.transport.desc' },
];

export const TOTAL_COMMANDS = BACKEND_MODULES.reduce((total, item) => total + item.count, 0);
