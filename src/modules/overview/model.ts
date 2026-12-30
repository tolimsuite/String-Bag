import type { TrafficCounters } from '@/utils';

export {
  createTrafficSeries,
  formatAlgorithmName,
  formatBytes,
  formatDuration,
  formatLatency,
  formatMegaBytes,
  formatPlatform,
  formatRate,
  nextTrafficSeries,
  splitRate,
} from '@/utils';
export type { TrafficCounters, TrafficSeries } from '@/utils';

export interface MemoryInfo {
  total_bytes: number;
  app_bytes: number;
  kernel_bytes: number;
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

export interface OptimizationStats {
  cycles: number;
  healthy: boolean;
  strategy: string | null;
  rtt_ms: number | null;
  bandwidth_bps: number;
  pacing_rate_bps: number;
  inflight_budget_bytes: number;
  cycle_ms: number;
  last_cycle_at_ms: number;
  last_error: string | null;
  benchmark?: BenchmarkResult | null;
}

export interface BenchmarkResult {
  baseline_ms: number;
  accelerated_ms: number;
  speedup_percent: number;
  requests: number;
}

export interface AccelerationInfo {
  active: boolean;
  uptime_secs: number;
  profile: string | null;
  applied: number;
  unchanged: number;
  unsupported: number;
  failed: number;
  pending_authorization: boolean;
  optimization: OptimizationStats;
}

export interface ToggleAccelerationResult {
  info: AccelerationInfo | null;
  error: string | null;
}

export interface OverviewSnapshot {
  uptime_secs: number;
  hostname: string;
  local_ip: string | null;
  gateway: string | null;
  platform: string;
  platform_supported: boolean;
  app_version: string;
  memory: MemoryInfo;
  traffic: TrafficCounters | null;
  pool: PoolStats;
  acceleration: AccelerationInfo;
  requests_total: number;
  dns_queries_total: number;
  recent_requests: RequestRecord[];
  recent_dns_queries: DnsRecord[];
}

export interface Tunable {
  key: string;
  value: string | null;
  description: string;
  kind: string;
  requires_root: boolean;
  supported: boolean;
}

export interface TuningProfile {
  name: string;
  description: string;
  settings: { key: string; value: string }[];
}

export interface TuningSummary {
  supported: number;
  total: number;
  profiles: number;
}

export interface NestExtendedReport {
  msquic_impl: string;
  netfast_impl: string;
  toeplitz_hash: number;
  netfast_hash: number;
  msquic_self_test_ok: boolean;
  netfast_self_test_ok: boolean;
}

export interface TrochilusXtcpReport {
  xtcp_version: string;
  self_test_ok: boolean;
}

export interface QueenExtendedReport {
  kcp_io_fast_nodelay: boolean;
  kcp2_std_mtu: number;
  embassy_mtu: number;
  conv_next: number;
  tquic_ranges_ok: boolean;
  tquic_window_ok: boolean;
  tquic_timer_ok: boolean;
  quiche_ranges_ok: boolean;
  quiche_flow_ok: boolean;
  quiche_minmax_ok: boolean;
  quiche_buffers_ok: boolean;
  quiche_rand_ok: boolean;
}

export interface CongestionDemo {
  kind: string;
  initial_window: number;
  window_after_ack: number;
  state_after_ack: string;
  pacing_rate_bps: number | null;
  window_after_loss: number;
  state_after_loss: string;
}

export interface ServiceHealth {
  key: 'nest' | 'trochilus' | 'queen';
  name: string;
  language: string;
  ok: boolean | null;
  latency_ms: number | null;
}

export type RequestRoute = 'error' | 'cache' | 'coalesced' | 'reused' | 'new';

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
