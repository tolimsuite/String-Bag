import type { MessageKey } from '@/locales';
import { splitRate } from '@/utils';
import type { TrafficCounters } from '@/utils';

export type { TrafficCounters } from '@/utils';

export interface RequestRecord {
  id: number;
  timestamp_ms: number;
  method: string;
  url: string;
  host: string;
  status: number | null;
  bytes_sent: number;
  bytes_received: number;
  elapsed_ms: number;
  from_cache: boolean;
  coalesced: boolean;
  reused_connection: boolean;
  error: string | null;
}

export interface DnsRecord {
  id: number;
  timestamp_ms: number;
  host: string;
  addresses: string[];
  elapsed_ms: number;
  ok: boolean;
  error: string | null;
}

export interface PoolStats {
  hits: number;
  misses: number;
  created: number;
  evicted: number;
  expired: number;
  idle: number;
  idle_hosts: number;
}

export interface LatencySummary {
  count: number;
  min_ms: number;
  max_ms: number;
  avg_ms: number;
  p50_ms: number;
  p90_ms: number;
  p99_ms: number;
}

export interface HistogramSnapshot {
  total: number;
  summary: LatencySummary;
}

export interface MetricsSnapshot {
  counters: Record<string, number>;
  histograms: Record<string, HistogramSnapshot>;
}

export interface TrafficSnapshot {
  traffic: TrafficCounters | null;
  pool: PoolStats;
  requests_total: number;
  dns_queries_total: number;
  recent_requests: RequestRecord[];
  recent_dns_queries: DnsRecord[];
}

export interface AdaptiveWindowStats {
  window: number;
  state: string;
  min_window: number;
  max_window: number;
  in_flight: number;
  waiting: number;
  successes: number;
  failures: number;
  min_rtt_ms: number | null;
  srtt_ms: number | null;
}

export interface TrafficSample {
  down: number;
  up: number;
}

export const TRAFFIC_HISTORY_SAMPLES = 60;

export function createTrafficHistory(): TrafficSample[] {
  return Array.from({ length: TRAFFIC_HISTORY_SAMPLES }, () => ({ down: 0, up: 0 }));
}

export function historyMax(history: TrafficSample[]): number {
  let max = 0;
  for (const sample of history) {
    if (sample.down > max) {
      max = sample.down;
    }
    if (sample.up > max) {
      max = sample.up;
    }
  }
  return max;
}

export interface RateDisplay {
  value: number;
  decimals: number;
  unit: string;
}

export function rateDisplay(rate: number): RateDisplay {
  const { value, unit } = splitRate(rate);
  const numeric = Number.parseFloat(value);
  const fraction = value.split('.')[1];
  return {
    value: Number.isFinite(numeric) ? numeric : 0,
    decimals: fraction ? fraction.length : 0,
    unit,
  };
}

export function formatCount(value: number | null | undefined): string {
  if (value === null || value === undefined || !Number.isFinite(value)) {
    return '—';
  }
  return value.toLocaleString();
}

export function formatPercent(value: number | null, digits = 1): string {
  if (value === null || !Number.isFinite(value)) {
    return '—';
  }
  return `${value.toFixed(digits)}%`;
}

export type RequestRoute = 'new' | 'reused' | 'cache' | 'coalesced' | 'error';

export const ROUTE_ORDER: RequestRoute[] = ['new', 'reused', 'cache', 'coalesced', 'error'];

export const ROUTE_MESSAGE_KEYS: Record<RequestRoute, MessageKey> = {
  new: 'pages.traffic.routes.new',
  reused: 'pages.traffic.routes.reused',
  cache: 'pages.traffic.routes.cache',
  coalesced: 'pages.traffic.routes.coalesced',
  error: 'pages.traffic.routes.error',
};

export function requestRoute(record: RequestRecord): RequestRoute {
  if (record.error || record.status === null) {
    return 'error';
  }
  if (record.from_cache) {
    return 'cache';
  }
  if (record.coalesced) {
    return 'coalesced';
  }
  if (record.reused_connection) {
    return 'reused';
  }
  return 'new';
}

export function routeCounts(records: RequestRecord[]): Record<RequestRoute, number> {
  const counts: Record<RequestRoute, number> = {
    new: 0,
    reused: 0,
    cache: 0,
    coalesced: 0,
    error: 0,
  };
  for (const record of records) {
    counts[requestRoute(record)] += 1;
  }
  return counts;
}

export function dnsSuccessRate(records: DnsRecord[]): number | null {
  if (records.length === 0) {
    return null;
  }
  const succeeded = records.filter((record) => record.ok).length;
  return (succeeded / records.length) * 100;
}

export type HostSort = 'traffic' | 'requests' | 'download';

export interface HostTraffic {
  host: string;
  download: number;
  upload: number;
  total: number;
  requests: number;
}

export function aggregateHosts(records: RequestRecord[]): HostTraffic[] {
  const map = new Map<string, HostTraffic>();
  for (const record of records) {
    const host = record.host || record.url || 'unknown';
    const existing = map.get(host);
    if (existing) {
      existing.download += record.bytes_received;
      existing.upload += record.bytes_sent;
      existing.total += record.bytes_received + record.bytes_sent;
      existing.requests += 1;
    } else {
      map.set(host, {
        host,
        download: record.bytes_received,
        upload: record.bytes_sent,
        total: record.bytes_received + record.bytes_sent,
        requests: 1,
      });
    }
  }
  return [...map.values()];
}

export function sortHosts(hosts: HostTraffic[], sort: HostSort): HostTraffic[] {
  return [...hosts].sort((left, right) => {
    const primary =
      sort === 'requests'
        ? right.requests - left.requests
        : sort === 'download'
          ? right.download - left.download
          : right.total - left.total;
    if (primary !== 0) {
      return primary;
    }
    if (right.total !== left.total) {
      return right.total - left.total;
    }
    return left.host.localeCompare(right.host);
  });
}

export function trafficShare(value: number, total: number): number {
  if (!Number.isFinite(value) || !Number.isFinite(total) || total <= 0) {
    return 0;
  }
  return Math.min(100, Math.max(0, (value / total) * 100));
}

export type WindowStateKind = 'slowStart' | 'steady' | 'unknown';

export function windowStateKind(state: string | null | undefined): WindowStateKind {
  const normalized = (state ?? '').toLowerCase().replace(/[^a-z]/g, '');
  if (normalized === 'slowstart') {
    return 'slowStart';
  }
  if (normalized === 'steady') {
    return 'steady';
  }
  return 'unknown';
}
