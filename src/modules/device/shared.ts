import type { MessageKey } from '@/locales';
import { callCommand } from '@/requests';

export type EventKind =
  | 'process'
  | 'activity'
  | 'communication'
  | 'network'
  | 'file'
  | 'dlp'
  | 'system';

export type EventSeverity = 'info' | 'warning' | 'high' | 'critical';

export interface EndpointPolicy {
  captureEnabled: boolean;
  activityEnabled: boolean;
  activityIntervalSecs: number;
  processTrackingEnabled: boolean;
  communicationTrackingEnabled: boolean;
  internetTrackingEnabled: boolean;
  domainPolicyEnabled: boolean;
  blockedDomains: string[];
  allowedDomains: string[];
  screenRecordingEnabled: boolean;
  recordingFrameIntervalSecs: number;
  dlpEnabled: boolean;
  clipboardDlpEnabled: boolean;
  blockSensitiveClipboard: boolean;
  sensitiveExtensions: string[];
  sensitiveKeywords: string[];
  watchedDirectories: string[];
  remoteAssistanceEnabled: boolean;
}

export interface EndpointConfig {
  deviceUid: string;
  deviceName: string;
  serverUrl: string;
  enrollmentToken: string;
  enabled: boolean;
  autoLaunch: boolean;
  silentStart: boolean;
  backgroundMode: boolean;
  policy: EndpointPolicy;
}

export interface EmployeeRef {
  id: string;
  employeeNumber: string;
  name: string;
  department: string | null;
}

export interface RoomRef {
  id: string;
  platform: string;
  platformRoomId: string;
  displayName: string | null;
}

export interface EndpointBinding {
  kind: 'unbound' | 'employee' | 'room';
  employee: EmployeeRef | null;
  room: RoomRef | null;
}

export interface EndpointEvent {
  eventId: string;
  kind: EventKind;
  occurredAt: string;
  appName: string | null;
  windowTitle: string | null;
  url: string | null;
  domain: string | null;
  pid: number | null;
  processName: string | null;
  filePath: string | null;
  severity: EventSeverity | null;
  summary: string;
  details: unknown;
}

export interface PermissionStatus {
  screen: string;
  clipboard: string;
  accessibility: string;
  browserHistory: string;
}

export interface RemoteMessage {
  id: string;
  text: string;
  receivedAt: string;
}

export interface EndpointStatus {
  running: boolean;
  configured: boolean;
  registered: boolean;
  connected: boolean;
  serverUrl: string;
  deviceUid: string;
  deviceCode: string;
  deviceName: string;
  deviceNumber: string | null;
  binding: EndpointBinding;
  policy: EndpointPolicy;
  policyRevision: number;
  lastSyncAt: string | null;
  lastHeartbeatAt: string | null;
  lastError: string | null;
  spoolPending: number;
  eventsSent: number;
  eventsQueued: number;
  screenshotsSent: number;
  currentApp: string | null;
  currentWindowTitle: string | null;
  currentUrl: string | null;
  statusPhase: string;
  permissions: PermissionStatus;
  recording: boolean;
  recordingId: string | null;
  lastRemoteMessage: RemoteMessage | null;
  recentEvents: EndpointEvent[];
  autoLaunch: boolean;
  silentStart: boolean;
  backgroundMode: boolean;
}

export const EVENT_KINDS: EventKind[] = [
  'process',
  'activity',
  'communication',
  'network',
  'file',
  'dlp',
  'system',
];

export const EVENT_KIND_KEYS: Record<EventKind, MessageKey> = {
  process: 'pages.endpoint.kind.process',
  activity: 'pages.endpoint.kind.activity',
  communication: 'pages.endpoint.kind.communication',
  network: 'pages.endpoint.kind.network',
  file: 'pages.endpoint.kind.file',
  dlp: 'pages.endpoint.kind.dlp',
  system: 'pages.endpoint.kind.system',
};

export const EVENT_SEVERITY_KEYS: Record<EventSeverity, MessageKey> = {
  info: 'pages.endpoint.severity.info',
  warning: 'pages.endpoint.severity.warning',
  high: 'pages.endpoint.severity.high',
  critical: 'pages.endpoint.severity.critical',
};

export const EVENT_SEVERITY_COLORS: Record<EventSeverity, string> = {
  info: 'default',
  warning: 'gold',
  high: 'orange',
  critical: 'red',
};

const PHASE_KEYS: Record<string, MessageKey> = {
  active: 'pages.endpoint.phase.active',
  idle: 'pages.endpoint.phase.idle',
  locked: 'pages.endpoint.phase.locked',
  paused: 'pages.endpoint.phase.paused',
};

export function eventKindKey(kind: EventKind): MessageKey {
  return EVENT_KIND_KEYS[kind];
}

export function severityKey(severity: EventSeverity): MessageKey {
  return EVENT_SEVERITY_KEYS[severity];
}

export function phaseKey(phase: string): MessageKey | null {
  return PHASE_KEYS[phase] ?? null;
}

export function endpointStatus(): Promise<EndpointStatus> {
  return callCommand<EndpointStatus>('endpoint_status');
}

export function endpointConfig(): Promise<EndpointConfig> {
  return callCommand<EndpointConfig>('endpoint_config');
}

export function endpointSaveConfig(config: EndpointConfig): Promise<EndpointStatus> {
  return callCommand<EndpointStatus>('endpoint_save_config', { config });
}

export function endpointStart(): Promise<EndpointStatus> {
  return callCommand<EndpointStatus>('endpoint_start');
}

export function endpointStop(): Promise<EndpointStatus> {
  return callCommand<EndpointStatus>('endpoint_stop');
}

export function endpointSyncNow(): Promise<EndpointStatus> {
  return callCommand<EndpointStatus>('endpoint_sync_now');
}

export function endpointRecentEvents(limit?: number): Promise<EndpointEvent[]> {
  return callCommand<EndpointEvent[]>(
    'endpoint_recent_events',
    limit === undefined ? {} : { limit },
  );
}

export function formatTimestamp(value: string | null | undefined): string {
  if (!value) {
    return '--';
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return date.toLocaleString();
}

export function parsePolicyList(text: string): string[] {
  const seen = new Set<string>();
  const items: string[] = [];
  for (const part of text.split(/[\n,，]+/)) {
    const trimmed = part.trim();
    if (trimmed && !seen.has(trimmed)) {
      seen.add(trimmed);
      items.push(trimmed);
    }
  }
  return items;
}

export function formatPolicyList(items: string[]): string {
  return items.join('\n');
}

export function sortEventsNewestFirst(events: EndpointEvent[]): EndpointEvent[] {
  return [...events].sort((left, right) => {
    const leftTime = Date.parse(left.occurredAt);
    const rightTime = Date.parse(right.occurredAt);
    if (Number.isNaN(leftTime) || Number.isNaN(rightTime)) {
      return 0;
    }
    return rightTime - leftTime;
  });
}

export function countEventsByKind(events: EndpointEvent[]): Record<EventKind, number> {
  const counts: Record<EventKind, number> = {
    process: 0,
    activity: 0,
    communication: 0,
    network: 0,
    file: 0,
    dlp: 0,
    system: 0,
  };
  for (const event of events) {
    counts[event.kind] += 1;
  }
  return counts;
}

export function isDlpEvent(event: EndpointEvent): boolean {
  return event.kind === 'dlp' || event.kind === 'file';
}

export function asDetailRecord(value: unknown): Record<string, unknown> | null {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    return null;
  }
  return value as Record<string, unknown>;
}

export type EventSourceKind =
  | 'browserHistory'
  | 'systemConnection'
  | 'browserWindow'
  | 'engine'
  | 'other';

export function eventSourceKind(details: unknown): EventSourceKind | null {
  const record = asDetailRecord(details);
  const source = record?.source;
  if (typeof source !== 'string' || !source.trim()) {
    return null;
  }
  switch (source) {
    case 'browser_history':
      return 'browserHistory';
    case 'system_connection':
      return 'systemConnection';
    case 'browser':
      return 'browserWindow';
    case 'http':
    case 'dns':
    case 'preconnect':
    case 'dialer':
    case 'tcp_probe':
      return 'engine';
    default:
      return 'other';
  }
}

export function detailDurationSecs(details: unknown): number | null {
  const record = asDetailRecord(details);
  const value = record?.durationSecs;
  return typeof value === 'number' && Number.isFinite(value) && value >= 0
    ? value
    : null;
}

export function detailRemoteEndpoint(details: unknown): string | null {
  const record = asDetailRecord(details);
  if (!record) {
    return null;
  }
  const address =
    typeof record.remoteAddress === 'string' ? record.remoteAddress.trim() : '';
  const port = record.remotePort;
  if (!address) {
    return null;
  }
  if (typeof port === 'number' || typeof port === 'string') {
    return `${address}:${port}`;
  }
  return address;
}

export function extractProcessRows(details: unknown): Record<string, unknown>[] {
  const record = asDetailRecord(details);
  if (!record || !Array.isArray(record.processes)) {
    return [];
  }
  const rows: Record<string, unknown>[] = [];
  for (const item of record.processes) {
    const row = asDetailRecord(item);
    if (row) {
      rows.push(row);
    }
    if (rows.length >= 20) {
      break;
    }
  }
  return rows;
}

export function formatDetailValue(value: unknown): string {
  if (value === null || value === undefined) {
    return '--';
  }
  if (typeof value === 'string') {
    return value;
  }
  if (typeof value === 'number' || typeof value === 'boolean') {
    return String(value);
  }
  return JSON.stringify(value);
}

export function formatEventDetails(details: unknown): string {
  if (details === null || details === undefined) {
    return '';
  }
  if (typeof details === 'object' && !Array.isArray(details)) {
    const record = details as Record<string, unknown>;
    if (Object.keys(record).length === 0) {
      return '';
    }
  }
  return JSON.stringify(details, null, 2);
}
