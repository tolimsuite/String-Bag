import type { MessageKey } from '@/locales';
import type { TrafficCounters } from '@/utils';
import { formatClockTime } from '@/utils';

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

export interface RequestsSnapshot {
  traffic: TrafficCounters | null;
  pool: PoolStats;
  requests_total: number;
  dns_queries_total: number;
  recent_requests: RequestRecord[];
  recent_dns_queries: DnsRecord[];
}

export type RequestsTab = 'connections' | 'dns';

export type ConnectionFilter = 'all' | 'ok' | 'failed' | 'cached';

export type DnsFilter = 'all' | 'ok' | 'failed';

export type ConnectionSort = 'time' | 'duration' | 'traffic';

export type HostSort = 'connections' | 'traffic';

export type RequestRoute = 'new' | 'reused' | 'cache' | 'coalesced' | 'error';

export const ROUTE_MESSAGE_KEYS: Record<RequestRoute, MessageKey> = {
  new: 'pages.requests.route.new',
  reused: 'pages.requests.route.reused',
  cache: 'pages.requests.route.cache',
  coalesced: 'pages.requests.route.coalesced',
  error: 'pages.requests.route.error',
};

export const ROUTE_ORDER: RequestRoute[] = ['new', 'reused', 'cache', 'coalesced', 'error'];

export interface TimeGroup<T> {
  key: number;
  time: string;
  items: T[];
}

export interface HostSummary {
  host: string;
  route: RequestRoute;
  connections: number;
  traffic: number;
}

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

export function requestPath(url: string): string {
  const stripped = url.replace(/^[a-z][a-z0-9+.-]*:\/\/[^/]+/i, '');
  return stripped || '/';
}

export function dnsRecordType(record: DnsRecord): string {
  if (record.addresses.some((address) => /^\d+\.\d+\.\d+\.\d+/.test(address))) {
    return 'A';
  }
  if (record.addresses.some((address) => address.includes(':'))) {
    return 'AAAA';
  }
  return 'DNS';
}

export function groupByMinute<T>(
  records: T[],
  timestampOf: (record: T) => number,
): TimeGroup<T>[] {
  const groups: TimeGroup<T>[] = [];
  for (const record of records) {
    const timestamp = timestampOf(record);
    const minute = Math.floor(timestamp / 60000);
    const last = groups[groups.length - 1];
    if (last && last.key === minute) {
      last.items.push(record);
    } else {
      groups.push({ key: minute, time: formatClockTime(timestamp, false), items: [record] });
    }
  }
  return groups;
}

export function average(values: number[]): number | null {
  if (values.length === 0) {
    return null;
  }
  return values.reduce((sum, value) => sum + value, 0) / values.length;
}

export function averageRate(bytes: number, elapsedMs: number): number | null {
  if (!Number.isFinite(elapsedMs) || elapsedMs <= 0) {
    return null;
  }
  return bytes / (elapsedMs / 1000);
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

export function aggregateHosts(records: RequestRecord[]): HostSummary[] {
  const map = new Map<string, HostSummary>();
  for (const record of records) {
    const host = record.host || record.url;
    const existing = map.get(host);
    const route = requestRoute(record);
    const bytes = record.bytes_sent + record.bytes_received;
    if (existing) {
      existing.connections += 1;
      existing.traffic += bytes;
      existing.route = route;
    } else {
      map.set(host, { host, route, connections: 1, traffic: bytes });
    }
  }
  return [...map.values()];
}
