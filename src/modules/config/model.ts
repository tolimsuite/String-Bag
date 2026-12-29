import type { MessageKey, MessageParams } from '@/locales';

export type Translate = (key: MessageKey, params?: MessageParams) => string;

export interface Tunable {
  key: string;
  value: string | null;
  description: string;
  kind: string;
  requires_root: boolean;
  supported: boolean;
}

export interface TuningSnapshot {
  platform: string;
  captured_at_unix: number;
  values: Record<string, string>;
}

export interface TuningSetting {
  key: string;
  value: string;
}

export interface TuningProfile {
  name: string;
  description: string;
  settings: TuningSetting[];
}

export type ApplyStatus = 'Applied' | 'Unchanged' | 'Unsupported' | { Failed: string };

export interface ApplyOutcome {
  key: string;
  previous: string | null;
  requested: string;
  status: ApplyStatus;
}

export interface ApplyReport {
  platform: string;
  outcomes: ApplyOutcome[];
  snapshot: TuningSnapshot | null;
}

export interface SnapshotFileReport {
  path: string;
  platform: string;
  entries: number;
}

export interface AccelerationInfo {
  active: boolean;
  uptime_secs: number;
  profile: string | null;
  applied: number;
  unchanged: number;
  unsupported: number;
  failed: number;
}

export interface ConfigOverviewSnapshot {
  platform: string;
  platform_supported: boolean;
  acceleration: AccelerationInfo;
}

export type ConfigTab = 'profiles' | 'tunables' | 'snapshots';

export type TunableFilter = 'all' | 'supported' | 'root' | 'unsupported';

export type OutcomeStatus = 'applied' | 'unchanged' | 'unsupported' | 'failed';

export type ReportContext = 'profile' | 'rollback' | 'restore';

export type SnapshotSource = 'captured' | 'loaded';

export type RestoringTarget = 'rollback' | SnapshotSource;

export interface ReportState {
  report: ApplyReport;
  context: ReportContext;
  profileName: string | null;
  at: number;
  snapshotSource: SnapshotSource | null;
}

export interface LastAppliedSnapshot {
  snapshot: TuningSnapshot;
  profileName: string;
}

export interface RestoreError {
  message: string;
  source: SnapshotSource;
}

const PROFILE_NAME_KEYS: Record<string, MessageKey> = {
  throughput: 'pages.config.profiles.name.throughput',
  low_latency: 'pages.config.profiles.name.low_latency',
};

export function profileDisplayName(name: string, t: Translate): string {
  const key = PROFILE_NAME_KEYS[name];
  return key ? t(key) : name;
}

export function outcomeStatusKind(status: ApplyStatus): OutcomeStatus {
  if (typeof status === 'string') {
    if (status === 'Applied') {
      return 'applied';
    }
    if (status === 'Unchanged') {
      return 'unchanged';
    }
    return 'unsupported';
  }
  if (status && typeof status === 'object' && 'Failed' in status) {
    return 'failed';
  }
  return 'unsupported';
}

export function outcomeFailureMessage(status: ApplyStatus): string | null {
  if (status && typeof status === 'object' && 'Failed' in status) {
    return typeof status.Failed === 'string' ? status.Failed : String(status.Failed);
  }
  return null;
}

export function reportCounts(report: ApplyReport): Record<OutcomeStatus, number> {
  const counts: Record<OutcomeStatus, number> = {
    applied: 0,
    unchanged: 0,
    unsupported: 0,
    failed: 0,
  };
  for (const outcome of report.outcomes) {
    counts[outcomeStatusKind(outcome.status)] += 1;
  }
  return counts;
}

export function tunableKindLabel(kind: string, t: Translate): string {
  if (kind === 'integer') {
    return t('pages.config.tunables.kind.integer');
  }
  if (kind === 'choice') {
    return t('pages.config.tunables.kind.choice');
  }
  const listMatch = /^integer-list\((\d+)\)$/.exec(kind);
  if (listMatch) {
    return t('pages.config.tunables.kind.integerList', { count: listMatch[1] });
  }
  return kind;
}

export function formatTimestamp(unixSeconds: number): string {
  if (!Number.isFinite(unixSeconds) || unixSeconds <= 0) {
    return '—';
  }
  const date = new Date(unixSeconds * 1000);
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(
    date.getHours(),
  )}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`;
}
