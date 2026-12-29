import type { MessageKey, MessageParams } from '@/locales';

import * as api from './requests';

export interface HttpHeader {
  name: string;
  value: string;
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

export interface ProbeReport {
  target: string;
  resolved_addr: string | null;
  attempts: number;
  successes: number;
  failures: number;
  loss_rate: number;
  summary: LatencySummary;
  jitter_ms: number;
  samples_ms: number[];
}

export interface ThroughputReport {
  bytes: number;
  elapsed_ms: number;
  mb_per_sec: number;
  connect_ms: number;
  chunk_bytes: number;
}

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

export interface VendorSelfCheck {
  nest_version: string;
  nest_kcp_roundtrip_ok: boolean;
  nest_msquic_self_test_ok: boolean;
  nest_netfast_self_test_ok: boolean;
  nest_msquic_toeplitz_hash: number;
  nest_netfast_hash: number;
  trochilus_version: string;
  trochilus_echo_roundtrip_ok: boolean;
  trochilus_xtcp_self_test_ok: boolean;
  queen_version: string;
  queen_congestion_growth_ok: boolean;
  queen_kcp_core_available: boolean;
  queen_transport_compiled_ok: boolean;
  queen_quic_modules_compiled_ok: boolean;
  vendor_versions: VendorVersions;
}

export interface NestVersions {
  nest: string;
  kcp_impl: string;
  msquic_impl: string;
  netfast_impl: string;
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

export interface TrochilusEchoReport {
  input_len: number;
  output_len: number;
  output: string;
  matched: boolean;
  trochilus_version: string;
  brynet_version: string;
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

export interface QuicVendorItem {
  name: string;
  language: string;
  source_path: string;
  tls_backend: string;
  compiled: boolean;
  notes: string;
}

export interface QueenQuicReport {
  queen_version: string;
  quic_version: string;
  upstream_versions: string;
  vendors: QuicVendorItem[];
}

export interface QueenKcpReport {
  conv: number;
  sent: number;
  wait_snd: number;
  packets: number;
  first_packet_len: number;
  hit_conv: number | null;
  clock_ms: number;
  session_type: string;
}

export interface HttpResponse {
  status: number;
  headers: [string, string][];
  body: number[] | string;
  final_url: string;
  from_cache: boolean;
  coalesced: boolean;
  reused_connection: boolean;
  compressed: boolean;
  elapsed_ms: number;
}

export interface UrlReport {
  scheme: string;
  host: string;
  port: number;
  path: string;
  host_header: string;
  normalized: string;
  default_port: number;
  joined: string | null;
}

export interface AdaptiveWindowReport {
  initial_window: number;
  min_window: number;
  max_window: number;
  additive_increase: number;
  backoff_factor: number;
  error_backoff_factor: number;
  delay_backoff_factor: number;
  target_queue_ratio: number;
  rtt_window_ms: number;
}

export interface PoolConfigReport {
  connect: Record<string, unknown>;
  connect_timeout_ms: number;
  happy_eyeballs_delay_ms: number;
  max_idle_per_host: number;
  max_idle_total: number;
  idle_timeout_ms: number;
  max_lifetime_ms: number | null;
  tls_enabled: boolean;
}

export interface ClientConfigReport {
  request_timeout_ms: number;
  user_agent: string;
  enable_compression: boolean;
  coalesce: boolean;
  max_redirects: number;
  cache_capacity: number;
  default_cache_ttl_ms: number | null;
  max_body_bytes: number | null;
  adaptive_window: AdaptiveWindowReport | null;
  pool: PoolConfigReport;
  limiter_enabled: boolean;
}

export interface CacheClearReport {
  before: number;
  after: number;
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

export interface PreconnectReport {
  scheme: string;
  host: string;
  port: number;
  requested: number;
  established: number;
  idle: number;
  stats: PoolStats;
}

export interface ResolverReport {
  host: string;
  port: number;
  system_addrs: string[];
  cached_addrs: string[];
  hit_same: boolean;
  cache_len: number;
  ttl_ms: number;
  after_invalidate_len: number;
  after_clear_len: number;
  empty_after_clear: boolean;
}

export interface DialReport {
  host: string;
  port: number;
  prefer_ipv6: boolean;
  resolved: string[];
  interleaved: string[];
  peer: string;
  peer_addr: string | null;
  connected: boolean;
}

export interface TlsReport {
  alpn: string[];
  http11_alpn: boolean;
  tls_enabled: boolean;
}

export type AdaptiveWindowState = 'SlowStart' | 'Steady';

export interface AdaptiveWindowStats {
  window: number;
  state: AdaptiveWindowState;
  min_window: number;
  max_window: number;
  in_flight: number;
  waiting: number;
  successes: number;
  failures: number;
  min_rtt_ms: number | null;
  srtt_ms: number | null;
}

export interface HistogramSnapshot {
  total: number;
  summary: LatencySummary;
}

export interface MetricsSnapshot {
  counters: Record<string, number>;
  histograms: Record<string, HistogramSnapshot>;
}

export interface RttReport {
  input_samples: number;
  samples: number;
  srtt_ms: number | null;
  rttvar_ms: number;
  jitter_ms: number;
  latest_ms: number | null;
  min_rtt_ms: number | null;
  queue_delay_ms: number;
  queue_ratio: number;
  rto_ms: number | null;
}

export interface BandwidthSample {
  bytes: number;
  interval_ms: number;
}

export interface BandwidthReport {
  window_ms: number;
  bucket_count: number;
  samples: number;
  ignored: number;
  sample_rates_bps: number[];
  max_bps: number;
  after_reset_bps: number;
  samples_after_reset: number;
}

export interface DeliverySampleInput {
  delivered_bytes: number;
  interval_ms: number;
  rtt_ms: number;
  lost: boolean;
}

export interface AdaptiveReport {
  initial_rate: number;
  final_rate: number;
  pacing_rate: number;
  pacing_gain: number;
  state: string;
  estimated_bandwidth_bps: number;
  loss_streak: number;
  inflight_budget_bytes: number;
  samples_applied: number;
  state_history: string[];
  min_rate: number;
  max_rate: number;
  queue_target: number;
  srtt_ms: number | null;
  min_rtt_ms: number | null;
  rtt_samples: number;
  bandwidth_samples: number;
  bandwidth_max_bps: number;
  next_probe_ms: number | null;
}

export interface AdaptiveWindowDemo {
  initial_window: number;
  window_after_first: number;
  window_after_second: number;
  window_after_failure: number;
  state: AdaptiveWindowState;
  successes: number;
  failures: number;
  min_rtt_ms: number | null;
  stats: AdaptiveWindowStats;
  config_initial_window: number;
  config_max_window: number;
  config_additive_increase: number;
}

export interface DrrReport {
  schedule: string[];
  counts: Record<string, number>;
  interactive_count: number;
  bulk_count: number;
  total: number;
  flow_names: string[];
  removed_count: number;
  removed_first: string | null;
  remaining_interactive: number;
  duplicate_added: boolean;
  quantum_updated: boolean;
  missing_quantum_updated: boolean;
  flow_len_before: number;
  deficit_interactive_final: number;
  empty_after: boolean;
  default_queue_empty: boolean;
}

export interface BufferPoolStats {
  acquired: number;
  reused: number;
  allocated: number;
  idle: number;
}

export interface BufferPoolReport {
  standard_capacity: number;
  first_capacity: number;
  first_len_after_write: number;
  first_is_empty_after_write: boolean;
  stats_first: BufferPoolStats;
  idle_after_drop: number;
  reused_len: number;
  reused_capacity: number;
  stats_reused: BufferPoolStats;
  detached_len: number;
  idle_after_detach: number;
  stats_final: BufferPoolStats;
}

export interface TelemetryReport {
  counter_value: number;
  histogram_total: number;
  histogram_sample_len: number;
  histogram_snapshot: HistogramSnapshot;
  metrics_before_reset: MetricsSnapshot;
  metrics_after_reset: MetricsSnapshot;
  summary: LatencySummary;
  jitter_ms: number;
  p50_percentile: number;
  standalone_counter_reset: number;
  standalone_histogram_total_after_reset: number;
}

export interface AlgorithmSelfTest {
  rtt: RttReport;
  bandwidth: BandwidthReport;
  adaptive: AdaptiveReport;
  drr: DrrReport;
  buffer_pool: BufferPoolReport;
  telemetry: TelemetryReport;
  ready: boolean;
}

export interface PacerReport {
  rate: number;
  burst: number;
  first_try: boolean;
  second_try: boolean;
  delay_ms: number;
  acquire_ok: boolean;
  acquire_elapsed_ms: number;
  zero_acquire_ok: boolean;
  available_after: number;
}

export interface SharedPacerReport {
  initial_rate: number;
  initial_burst: number;
  initial_try: boolean;
  initial_second_try: boolean;
  updated_rate: number;
  updated_burst: number;
  delay_ms: number;
  acquire_ok: boolean;
  acquire_elapsed_ms: number;
  zero_acquire_ok: boolean;
  invalid_rate_rejected: boolean;
}

export interface PriorityReport {
  unbounded_capacity: number;
  unbounded_order: string[];
  try_pop_empty: string | null;
  bounded_capacity: number;
  bounded_full: boolean;
  timeout_push_accepted: boolean;
  popped_after_timeout: string | null;
  push_after_pop: boolean;
  timeout_pop_high: string | null;
  closed_flag: boolean;
  closed_rejects_push: boolean;
  closed_pop_existing: string | null;
  closed_pop_after_drain: string | null;
  pop_timeout_on_closed: string | null;
  len_after_close: number;
}

export interface AdaptivePacerReport {
  initial_rate: number;
  rate_after_first: number;
  pacing_rate_after_sample: number;
  pacer_rate_after_sample: number;
  pacer_burst_after_sample: number;
  state_after_first: string;
  pacing_rate_after_second: number;
  state_after_second: string;
  rate_after_loss: number;
  state_after_loss: string;
  try_acquire_ok: boolean;
  acquire_ok: boolean;
  zero_acquire_ok: boolean;
  oversized_rejected: boolean;
  final_rate: number;
  final_pacing_rate: number;
  final_state: string;
}

export interface QosSelfTest {
  pacer: PacerReport;
  shared_pacer: SharedPacerReport;
  priority: PriorityReport;
  adaptive_pacer: AdaptivePacerReport;
  ready: boolean;
}

export interface CompressionReport {
  algo: string;
  algo_name: string;
  accept_encoding: string;
  input_len: number;
  compressed_len: number;
  decompressed_len: number;
  ratio: number;
  roundtrip_ok: boolean;
  compressed_if_smaller_len: number | null;
  smaller_roundtrip_ok: boolean | null;
}

export interface CoalesceReport {
  workers: number;
  executions: number;
  shared_count: number;
  leader_count: number;
  all_values_match: boolean;
  in_flight_after: number;
  sequential_shared: boolean;
}

export interface DataCacheReport {
  capacity: number;
  default_ttl_ms: number;
  hit_value: string | null;
  missing_value: string | null;
  len_after_puts: number;
  expired_value: string | null;
  purged: number;
  len_after_purge: number;
  remove_returns: string | null;
  inserted_at_present: boolean;
  is_empty_after_clear: boolean;
  zero_ttl_len: number;
  zero_capacity_len: number;
}

export interface DataSelfTest {
  compression: CompressionReport;
  coalesce: CoalesceReport;
  cache: DataCacheReport;
  ready: boolean;
}

export interface KcpEchoReport {
  conv: number;
  fast_mode: boolean;
  nodelay_interval_ms: number;
  payload_len: number;
  sent_len: number;
  received_len: number;
  echoed: string;
  success: boolean;
  rounds: number;
  remaining_packets: number;
  mtu: number;
  send_window: number;
  recv_window: number;
  nest_version: string;
  nest_kcp_impl: string;
  queen_version: string;
}

export interface SocketDemoReport {
  nodelay: boolean;
  recv_buffer_size: number;
  send_buffer_size: number;
  keepalive: boolean;
  ttl: number;
  local_addr: string | null;
  peer_addr: string | null;
}

export type ToolCategoryId =
  | 'diagnostics'
  | 'vendor'
  | 'network'
  | 'algorithm'
  | 'qos'
  | 'data'
  | 'transport';

export type ToolIconName =
  | 'probe'
  | 'speed'
  | 'router'
  | 'dns'
  | 'latency'
  | 'versions'
  | 'shield'
  | 'kernel'
  | 'echo'
  | 'congestion'
  | 'quic'
  | 'kcp'
  | 'http'
  | 'url'
  | 'config'
  | 'pool'
  | 'cache'
  | 'window'
  | 'metrics'
  | 'preconnect'
  | 'dialer'
  | 'tls'
  | 'rtt'
  | 'bandwidth'
  | 'control'
  | 'drr'
  | 'memory'
  | 'telemetry'
  | 'selfTest'
  | 'pacer'
  | 'priority'
  | 'compress'
  | 'coalesce'
  | 'socket';

export type ToolResultView =
  | 'json'
  | 'value'
  | 'probe'
  | 'throughput'
  | 'latency'
  | 'versions'
  | 'self-check'
  | 'self-test'
  | 'tags'
  | 'compression'
  | 'socket'
  | 'kcp';

export type ToolFieldKind = 'text' | 'number' | 'textarea' | 'select' | 'switch';

export type ToolFieldValue = string | number | boolean | null;

export type ToolValues = Record<string, ToolFieldValue>;

export interface ToolFieldOption {
  value: string;
  labelKey: MessageKey;
}

export interface ToolField {
  name: string;
  kind: ToolFieldKind;
  labelKey: MessageKey;
  placeholderKey?: MessageKey;
  hintKey?: MessageKey;
  defaultValue?: ToolFieldValue;
  required?: boolean;
  min?: number;
  max?: number;
  step?: number;
  rows?: number;
  wide?: boolean;
  mono?: boolean;
  options?: ToolFieldOption[];
}

export interface ToolDefinition {
  id: string;
  category: ToolCategoryId;
  icon: ToolIconName;
  titleKey: MessageKey;
  descriptionKey: MessageKey;
  commands: string[];
  fields?: ToolField[];
  run: (values: ToolValues) => Promise<unknown>;
  resultView?: ToolResultView;
  wide?: boolean;
}

export interface ToolCategoryDefinition {
  id: ToolCategoryId;
  icon: ToolIconName;
  labelKey: MessageKey;
  descriptionKey: MessageKey;
}

export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'HEAD';

export const HTTP_METHODS: HttpMethod[] = ['GET', 'POST', 'PUT', 'PATCH', 'DELETE', 'HEAD'];

export const HTTP_BODY_METHODS: HttpMethod[] = ['POST', 'PUT', 'PATCH'];

export const HTTP_COMMANDS = ['http_request', 'http_get', 'http_post', 'http_head'];

export const HTTP_TITLE_KEY: MessageKey = 'pages.tools.http.title';

export const HTTP_DESCRIPTION_KEY: MessageKey = 'pages.tools.http.desc';

export class ToolInputError extends Error {
  readonly key: MessageKey;
  readonly params?: MessageParams;

  constructor(key: MessageKey, params?: MessageParams) {
    super(key);
    this.name = 'ToolInputError';
    this.key = key;
    this.params = params;
  }
}

export function textValue(values: ToolValues, name: string): string {
  const value = values[name];
  return typeof value === 'string' ? value : '';
}

export function numberValue(values: ToolValues, name: string): number | undefined {
  const value = values[name];
  return typeof value === 'number' && Number.isFinite(value) ? value : undefined;
}

export function booleanValue(values: ToolValues, name: string): boolean | undefined {
  const value = values[name];
  return typeof value === 'boolean' ? value : undefined;
}

export function buildInitialValues(fields?: ToolField[]): ToolValues {
  const values: ToolValues = {};
  for (const field of fields ?? []) {
    const fallback: ToolFieldValue =
      field.kind === 'switch'
        ? false
        : field.kind === 'select'
          ? (field.options?.[0]?.value ?? '')
          : field.kind === 'number'
            ? null
            : '';
    values[field.name] = field.defaultValue ?? fallback;
  }
  return values;
}

export function parseHeaderLines(text: string): HttpHeader[] {
  const headers: HttpHeader[] = [];
  const lines = text.split(/\r?\n/);
  for (let index = 0; index < lines.length; index += 1) {
    const raw = lines[index].trim();
    if (!raw) {
      continue;
    }
    const colon = raw.indexOf(':');
    const name = colon > 0 ? raw.slice(0, colon).trim() : '';
    if (!name) {
      throw new ToolInputError('pages.tools.error.headersLine', { line: index + 1 });
    }
    headers.push({ name, value: raw.slice(colon + 1).trim() });
  }
  return headers;
}

export function parseRttSamples(text: string): number[] {
  const tokens = text.split(/[\s,;，、]+/).filter(Boolean);
  if (tokens.length === 0) {
    throw new ToolInputError('pages.tools.error.rtt');
  }
  const samples: number[] = [];
  for (const token of tokens) {
    const value = Number(token);
    if (!Number.isFinite(value) || value < 0) {
      throw new ToolInputError('pages.tools.error.rttValue', { value: token });
    }
    samples.push(value);
  }
  return samples;
}

export function parseBandwidthSamples(text: string): BandwidthSample[] {
  const samples: BandwidthSample[] = [];
  const lines = text.split(/\r?\n/);
  for (let index = 0; index < lines.length; index += 1) {
    const raw = lines[index].trim();
    if (!raw) {
      continue;
    }
    const tokens = raw.split(/[,\s]+/).filter(Boolean);
    const bytes = tokens.length >= 2 ? Number(tokens[0]) : Number.NaN;
    const intervalMs = tokens.length >= 2 ? Number(tokens[1]) : Number.NaN;
    if (
      !Number.isInteger(bytes) ||
      bytes < 0 ||
      !Number.isInteger(intervalMs) ||
      intervalMs < 0
    ) {
      throw new ToolInputError('pages.tools.error.bandwidthLine', { line: index + 1 });
    }
    samples.push({ bytes, interval_ms: intervalMs });
  }
  if (samples.length === 0) {
    throw new ToolInputError('pages.tools.error.samplesRequired');
  }
  return samples;
}

function parseLostFlag(token: string): boolean | null {
  const normalized = token.trim().toLowerCase();
  if (normalized === '' || normalized === 'false' || normalized === '0' || normalized === 'no' || normalized === 'n' || normalized === '否') {
    return false;
  }
  if (normalized === 'true' || normalized === '1' || normalized === 'yes' || normalized === 'y' || normalized === '是') {
    return true;
  }
  return null;
}

export function parseAdaptiveSamples(text: string): DeliverySampleInput[] {
  const samples: DeliverySampleInput[] = [];
  const lines = text.split(/\r?\n/);
  for (let index = 0; index < lines.length; index += 1) {
    const raw = lines[index].trim();
    if (!raw) {
      continue;
    }
    const tokens = raw.split(/[,\s]+/).filter(Boolean);
    const line = index + 1;
    if (tokens.length < 3 || tokens.length > 4) {
      throw new ToolInputError('pages.tools.error.adaptiveLine', { line });
    }
    const delivered = Number(tokens[0]);
    const interval = Number(tokens[1]);
    const rtt = Number(tokens[2]);
    const lost = tokens.length === 4 ? parseLostFlag(tokens[3]) : false;
    if (
      !Number.isInteger(delivered) ||
      delivered < 0 ||
      !Number.isInteger(interval) ||
      interval < 0 ||
      !Number.isFinite(rtt) ||
      rtt < 0 ||
      lost === null
    ) {
      throw new ToolInputError('pages.tools.error.adaptiveLine', { line });
    }
    samples.push({
      delivered_bytes: delivered,
      interval_ms: interval,
      rtt_ms: rtt,
      lost,
    });
  }
  if (samples.length === 0) {
    throw new ToolInputError('pages.tools.error.samplesRequired');
  }
  return samples;
}

export function stringifyJson(value: unknown): string {
  if (value === undefined) {
    return 'null';
  }
  try {
    return JSON.stringify(value, null, 2) ?? String(value);
  } catch {
    return String(value);
  }
}

const BODY_PREVIEW_LIMIT = 16 * 1024;
const HEX_PREVIEW_LIMIT = 256;

export interface ResponseBodyPreview {
  text: string;
  size: number;
  shown: number;
  truncated: boolean;
  binary: boolean;
}

function prettyJson(text: string): string {
  const trimmed = text.trim();
  if (!trimmed || (trimmed[0] !== '{' && trimmed[0] !== '[')) {
    return text;
  }
  try {
    return JSON.stringify(JSON.parse(trimmed), null, 2);
  } catch {
    return text;
  }
}

function looksBinary(bytes: Uint8Array): boolean {
  const sample = bytes.subarray(0, 1024);
  if (sample.length === 0) {
    return false;
  }
  let suspicious = 0;
  for (const byte of sample) {
    if (byte === 0) {
      return true;
    }
    if (byte < 0x09 || (byte > 0x0d && byte < 0x20) || byte === 0x7f) {
      suspicious += 1;
    }
  }
  return suspicious / sample.length > 0.1;
}

function formatHexPreview(bytes: Uint8Array): string {
  const rows: string[] = [];
  for (let offset = 0; offset < bytes.length; offset += 16) {
    const chunk = bytes.subarray(offset, offset + 16);
    const hex = Array.from(chunk, (byte) => byte.toString(16).padStart(2, '0')).join(' ');
    rows.push(`${offset.toString(16).padStart(4, '0')}  ${hex}`);
  }
  return rows.join('\n');
}

export function decodeResponseBody(response: Pick<HttpResponse, 'body'>): ResponseBodyPreview {
  const raw = response.body;
  if (typeof raw === 'string') {
    const size = new TextEncoder().encode(raw).length;
    const truncated = raw.length > BODY_PREVIEW_LIMIT;
    const slice = truncated ? raw.slice(0, BODY_PREVIEW_LIMIT) : raw;
    return {
      text: truncated ? slice : prettyJson(slice),
      size,
      shown: truncated ? new TextEncoder().encode(slice).length : size,
      truncated,
      binary: false,
    };
  }
  if (!Array.isArray(raw)) {
    return { text: '', size: 0, shown: 0, truncated: false, binary: false };
  }
  const size = raw.length;
  const bytes = Uint8Array.from(raw.slice(0, BODY_PREVIEW_LIMIT), (value) =>
    typeof value === 'number' ? value & 0xff : 0,
  );
  const truncated = size > BODY_PREVIEW_LIMIT;
  if (looksBinary(bytes)) {
    return {
      text: formatHexPreview(bytes.subarray(0, HEX_PREVIEW_LIMIT)),
      size,
      shown: bytes.length,
      truncated,
      binary: true,
    };
  }
  const decoded = new TextDecoder('utf-8').decode(bytes);
  return {
    text: truncated ? decoded : prettyJson(decoded),
    size,
    shown: bytes.length,
    truncated,
    binary: false,
  };
}

export interface ResponseFlagDefinition {
  key: 'from_cache' | 'coalesced' | 'reused_connection' | 'compressed';
  labelKey: MessageKey;
}

export const RESPONSE_FLAGS: ResponseFlagDefinition[] = [
  { key: 'from_cache', labelKey: 'pages.tools.http.flagCache' },
  { key: 'coalesced', labelKey: 'pages.tools.http.flagCoalesced' },
  { key: 'reused_connection', labelKey: 'pages.tools.http.flagReused' },
  { key: 'compressed', labelKey: 'pages.tools.http.flagCompressed' },
];

export const TOOL_CATEGORIES: ToolCategoryDefinition[] = [
  {
    id: 'diagnostics',
    icon: 'probe',
    labelKey: 'pages.tools.category.diagnostics',
    descriptionKey: 'pages.tools.category.diagnosticsDesc',
  },
  {
    id: 'vendor',
    icon: 'kernel',
    labelKey: 'pages.tools.category.vendor',
    descriptionKey: 'pages.tools.category.vendorDesc',
  },
  {
    id: 'network',
    icon: 'http',
    labelKey: 'pages.tools.category.network',
    descriptionKey: 'pages.tools.category.networkDesc',
  },
  {
    id: 'algorithm',
    icon: 'rtt',
    labelKey: 'pages.tools.category.algorithm',
    descriptionKey: 'pages.tools.category.algorithmDesc',
  },
  {
    id: 'qos',
    icon: 'pacer',
    labelKey: 'pages.tools.category.qos',
    descriptionKey: 'pages.tools.category.qosDesc',
  },
  {
    id: 'data',
    icon: 'compress',
    labelKey: 'pages.tools.category.data',
    descriptionKey: 'pages.tools.category.dataDesc',
  },
  {
    id: 'transport',
    icon: 'socket',
    labelKey: 'pages.tools.category.transport',
    descriptionKey: 'pages.tools.category.transportDesc',
  },
];

export const TOOLS: ToolDefinition[] = [
  {
    id: 'tcp-probe',
    category: 'diagnostics',
    icon: 'probe',
    titleKey: 'pages.tools.tcpProbe.title',
    descriptionKey: 'pages.tools.tcpProbe.desc',
    commands: ['tcp_probe'],
    resultView: 'probe',
    wide: true,
    fields: [
      {
        name: 'target',
        kind: 'text',
        labelKey: 'pages.tools.field.target',
        defaultValue: '127.0.0.1:80',
        required: true,
        wide: true,
        mono: true,
      },
      {
        name: 'attempts',
        kind: 'number',
        labelKey: 'pages.tools.field.attempts',
        defaultValue: 4,
        min: 1,
        max: 32,
        step: 1,
      },
      {
        name: 'intervalMs',
        kind: 'number',
        labelKey: 'pages.tools.field.intervalMs',
        defaultValue: 100,
        min: 0,
        max: 10000,
        step: 50,
      },
      {
        name: 'timeoutMs',
        kind: 'number',
        labelKey: 'pages.tools.field.timeoutMs',
        defaultValue: 500,
        min: 1,
        max: 60000,
        step: 100,
      },
    ],
    run: (values) =>
      api.tcpProbe({
        target: textValue(values, 'target').trim(),
        attempts: numberValue(values, 'attempts'),
        intervalMs: numberValue(values, 'intervalMs'),
        timeoutMs: numberValue(values, 'timeoutMs'),
      }),
  },
  {
    id: 'loopback-throughput',
    category: 'diagnostics',
    icon: 'speed',
    titleKey: 'pages.tools.loopbackThroughput.title',
    descriptionKey: 'pages.tools.loopbackThroughput.desc',
    commands: ['loopback_throughput'],
    resultView: 'throughput',
    fields: [
      {
        name: 'bytes',
        kind: 'number',
        labelKey: 'pages.tools.field.bytes',
        defaultValue: 1048576,
        min: 1024,
        step: 65536,
      },
      {
        name: 'chunkBytes',
        kind: 'number',
        labelKey: 'pages.tools.field.chunkBytes',
        defaultValue: 65536,
        min: 1024,
        step: 8192,
      },
    ],
    run: (values) =>
      api.loopbackThroughput({
        bytes: numberValue(values, 'bytes'),
        chunkBytes: numberValue(values, 'chunkBytes'),
      }),
  },
  {
    id: 'default-gateway',
    category: 'diagnostics',
    icon: 'router',
    titleKey: 'pages.tools.defaultGateway.title',
    descriptionKey: 'pages.tools.defaultGateway.desc',
    commands: ['default_gateway'],
    resultView: 'value',
    run: () => api.defaultGateway(),
  },
  {
    id: 'resolve-target',
    category: 'diagnostics',
    icon: 'dns',
    titleKey: 'pages.tools.resolveTarget.title',
    descriptionKey: 'pages.tools.resolveTarget.desc',
    commands: ['resolve_target'],
    resultView: 'tags',
    fields: [
      {
        name: 'target',
        kind: 'text',
        labelKey: 'pages.tools.field.target',
        defaultValue: 'localhost',
        required: true,
        wide: true,
        mono: true,
      },
    ],
    run: (values) => api.resolveTarget(textValue(values, 'target').trim()),
  },
  {
    id: 'connect-latency',
    category: 'diagnostics',
    icon: 'latency',
    titleKey: 'pages.tools.connectLatency.title',
    descriptionKey: 'pages.tools.connectLatency.desc',
    commands: ['connect_latency'],
    resultView: 'latency',
    fields: [
      {
        name: 'addr',
        kind: 'text',
        labelKey: 'pages.tools.field.addr',
        defaultValue: '127.0.0.1:80',
        required: true,
        mono: true,
      },
      {
        name: 'timeoutMs',
        kind: 'number',
        labelKey: 'pages.tools.field.timeoutMs',
        defaultValue: 500,
        min: 1,
        max: 60000,
        step: 100,
      },
    ],
    run: (values) =>
      api.connectLatency(textValue(values, 'addr').trim(), numberValue(values, 'timeoutMs')),
  },
  {
    id: 'vendor-versions',
    category: 'vendor',
    icon: 'versions',
    titleKey: 'pages.tools.vendorVersions.title',
    descriptionKey: 'pages.tools.vendorVersions.desc',
    commands: ['vendor_versions'],
    resultView: 'versions',
    run: () => api.vendorVersions(),
  },
  {
    id: 'vendor-linked-versions',
    category: 'vendor',
    icon: 'versions',
    titleKey: 'pages.tools.vendorLinkedVersions.title',
    descriptionKey: 'pages.tools.vendorLinkedVersions.desc',
    commands: ['vendor_linked_versions'],
    resultView: 'versions',
    run: () => api.vendorLinkedVersions(),
  },
  {
    id: 'vendor-self-check',
    category: 'vendor',
    icon: 'shield',
    titleKey: 'pages.tools.vendorSelfCheck.title',
    descriptionKey: 'pages.tools.vendorSelfCheck.desc',
    commands: ['vendor_self_check'],
    resultView: 'self-check',
    wide: true,
    run: () => api.vendorSelfCheck(),
  },
  {
    id: 'nest-versions',
    category: 'vendor',
    icon: 'kernel',
    titleKey: 'pages.tools.nestVersions.title',
    descriptionKey: 'pages.tools.nestVersions.desc',
    commands: ['nest_versions'],
    resultView: 'versions',
    run: () => api.nestVersions(),
  },
  {
    id: 'nest-extended',
    category: 'vendor',
    icon: 'kernel',
    titleKey: 'pages.tools.nestExtended.title',
    descriptionKey: 'pages.tools.nestExtended.desc',
    commands: ['nest_extended'],
    run: () => api.nestExtended(),
  },
  {
    id: 'trochilus-xtcp',
    category: 'vendor',
    icon: 'echo',
    titleKey: 'pages.tools.trochilusXtcp.title',
    descriptionKey: 'pages.tools.trochilusXtcp.desc',
    commands: ['trochilus_xtcp'],
    run: () => api.trochilusXtcp(),
  },
  {
    id: 'trochilus-echo',
    category: 'vendor',
    icon: 'echo',
    titleKey: 'pages.tools.trochilusEcho.title',
    descriptionKey: 'pages.tools.trochilusEcho.desc',
    commands: ['trochilus_echo'],
    fields: [
      {
        name: 'input',
        kind: 'text',
        labelKey: 'pages.tools.field.input',
        defaultValue: 'hello trochilus from hive',
        wide: true,
      },
    ],
    run: (values) => api.trochilusEcho(textValue(values, 'input') || undefined),
  },
  {
    id: 'queen-extended',
    category: 'vendor',
    icon: 'congestion',
    titleKey: 'pages.tools.queenExtended.title',
    descriptionKey: 'pages.tools.queenExtended.desc',
    commands: ['queen_extended'],
    run: () => api.queenExtended(),
  },
  {
    id: 'queen-congestion-algorithms',
    category: 'vendor',
    icon: 'congestion',
    titleKey: 'pages.tools.queenCongestionAlgorithms.title',
    descriptionKey: 'pages.tools.queenCongestionAlgorithms.desc',
    commands: ['queen_congestion_algorithms'],
    resultView: 'tags',
    run: () => api.queenCongestionAlgorithms(),
  },
  {
    id: 'queen-congestion-demo',
    category: 'vendor',
    icon: 'congestion',
    titleKey: 'pages.tools.queenCongestionDemo.title',
    descriptionKey: 'pages.tools.queenCongestionDemo.desc',
    commands: ['queen_congestion_demo'],
    run: () => api.queenCongestionDemo(),
  },
  {
    id: 'queen-quic-vendors',
    category: 'vendor',
    icon: 'quic',
    titleKey: 'pages.tools.queenQuicVendors.title',
    descriptionKey: 'pages.tools.queenQuicVendors.desc',
    commands: ['queen_quic_vendors'],
    run: () => api.queenQuicVendors(),
  },
  {
    id: 'queen-kcp-demo',
    category: 'vendor',
    icon: 'kcp',
    titleKey: 'pages.tools.queenKcpDemo.title',
    descriptionKey: 'pages.tools.queenKcpDemo.desc',
    commands: ['queen_kcp_demo'],
    fields: [
      {
        name: 'payload',
        kind: 'text',
        labelKey: 'pages.tools.field.payload',
        defaultValue: 'hello queen kcp',
        wide: true,
      },
    ],
    run: (values) => api.queenKcpDemo(textValue(values, 'payload') || undefined),
  },
  {
    id: 'parse-url',
    category: 'network',
    icon: 'url',
    titleKey: 'pages.tools.parseUrl.title',
    descriptionKey: 'pages.tools.parseUrl.desc',
    commands: ['parse_url'],
    fields: [
      {
        name: 'url',
        kind: 'text',
        labelKey: 'pages.tools.field.url',
        defaultValue: 'http://127.0.0.1:8080/path?x=1#frag',
        required: true,
        wide: true,
        mono: true,
      },
      {
        name: 'join',
        kind: 'text',
        labelKey: 'pages.tools.field.join',
        defaultValue: 'next',
        placeholderKey: 'pages.tools.placeholder.join',
        wide: true,
        mono: true,
      },
    ],
    run: (values) => api.parseUrl(textValue(values, 'url').trim(), textValue(values, 'join').trim() || undefined),
  },
  {
    id: 'client-config',
    category: 'network',
    icon: 'config',
    titleKey: 'pages.tools.clientConfig.title',
    descriptionKey: 'pages.tools.clientConfig.desc',
    commands: ['client_config'],
    run: () => api.clientConfig(),
  },
  {
    id: 'pool-stats',
    category: 'network',
    icon: 'pool',
    titleKey: 'pages.tools.poolStats.title',
    descriptionKey: 'pages.tools.poolStats.desc',
    commands: ['pool_stats'],
    run: () => api.poolStats(),
  },
  {
    id: 'clear-cache',
    category: 'network',
    icon: 'cache',
    titleKey: 'pages.tools.clearCache.title',
    descriptionKey: 'pages.tools.clearCache.desc',
    commands: ['clear_cache'],
    run: () => api.clearCache(),
  },
  {
    id: 'adaptive-window-stats',
    category: 'network',
    icon: 'window',
    titleKey: 'pages.tools.adaptiveWindowStats.title',
    descriptionKey: 'pages.tools.adaptiveWindowStats.desc',
    commands: ['adaptive_window_stats'],
    run: () => api.adaptiveWindowStats(),
  },
  {
    id: 'metrics-snapshot',
    category: 'network',
    icon: 'metrics',
    titleKey: 'pages.tools.metricsSnapshot.title',
    descriptionKey: 'pages.tools.metricsSnapshot.desc',
    commands: ['metrics_snapshot'],
    run: () => api.metricsSnapshot(),
  },
  {
    id: 'preconnect',
    category: 'network',
    icon: 'preconnect',
    titleKey: 'pages.tools.preconnect.title',
    descriptionKey: 'pages.tools.preconnect.desc',
    commands: ['preconnect'],
    fields: [
      {
        name: 'host',
        kind: 'text',
        labelKey: 'pages.tools.field.host',
        defaultValue: '127.0.0.1',
        required: true,
        mono: true,
      },
      {
        name: 'port',
        kind: 'number',
        labelKey: 'pages.tools.field.port',
        defaultValue: 80,
        required: true,
        min: 1,
        max: 65535,
        step: 1,
      },
      {
        name: 'count',
        kind: 'number',
        labelKey: 'pages.tools.field.count',
        defaultValue: 1,
        min: 1,
        max: 16,
        step: 1,
      },
      {
        name: 'scheme',
        kind: 'select',
        labelKey: 'pages.tools.field.scheme',
        defaultValue: 'http',
        options: [
          { value: 'http', labelKey: 'pages.tools.option.schemeHttp' },
          { value: 'https', labelKey: 'pages.tools.option.schemeHttps' },
        ],
      },
    ],
    run: (values) =>
      api.preconnect({
        host: textValue(values, 'host').trim(),
        port: numberValue(values, 'port') ?? 80,
        count: numberValue(values, 'count'),
        scheme: textValue(values, 'scheme') || undefined,
      }),
  },
  {
    id: 'resolve-host',
    category: 'network',
    icon: 'dns',
    titleKey: 'pages.tools.resolveHost.title',
    descriptionKey: 'pages.tools.resolveHost.desc',
    commands: ['resolve_host'],
    fields: [
      {
        name: 'host',
        kind: 'text',
        labelKey: 'pages.tools.field.host',
        defaultValue: 'localhost',
        required: true,
        mono: true,
      },
      {
        name: 'port',
        kind: 'number',
        labelKey: 'pages.tools.field.port',
        defaultValue: 443,
        required: true,
        min: 1,
        max: 65535,
        step: 1,
      },
      {
        name: 'cacheTtlMs',
        kind: 'number',
        labelKey: 'pages.tools.field.cacheTtlMs',
        defaultValue: 60000,
        min: 0,
        step: 1000,
      },
    ],
    run: (values) =>
      api.resolveHost({
        host: textValue(values, 'host').trim(),
        port: numberValue(values, 'port') ?? 443,
        cacheTtlMs: numberValue(values, 'cacheTtlMs'),
      }),
  },
  {
    id: 'dialer-demo',
    category: 'network',
    icon: 'dialer',
    titleKey: 'pages.tools.dialerDemo.title',
    descriptionKey: 'pages.tools.dialerDemo.desc',
    commands: ['dialer_demo'],
    fields: [
      {
        name: 'host',
        kind: 'text',
        labelKey: 'pages.tools.field.host',
        defaultValue: '127.0.0.1',
        required: true,
        mono: true,
      },
      {
        name: 'port',
        kind: 'number',
        labelKey: 'pages.tools.field.port',
        defaultValue: 80,
        required: true,
        min: 1,
        max: 65535,
        step: 1,
      },
      {
        name: 'preferIpv6',
        kind: 'switch',
        labelKey: 'pages.tools.field.preferIpv6',
        defaultValue: true,
        wide: true,
      },
    ],
    run: (values) =>
      api.dialerDemo({
        host: textValue(values, 'host').trim(),
        port: numberValue(values, 'port') ?? 80,
        preferIpv6: booleanValue(values, 'preferIpv6'),
      }),
  },
  {
    id: 'tls-info',
    category: 'network',
    icon: 'tls',
    titleKey: 'pages.tools.tlsInfo.title',
    descriptionKey: 'pages.tools.tlsInfo.desc',
    commands: ['tls_info'],
    run: () => api.tlsInfo(),
  },
  {
    id: 'rtt-estimate',
    category: 'algorithm',
    icon: 'rtt',
    titleKey: 'pages.tools.rttEstimate.title',
    descriptionKey: 'pages.tools.rttEstimate.desc',
    commands: ['rtt_estimate'],
    fields: [
      {
        name: 'samplesMs',
        kind: 'textarea',
        labelKey: 'pages.tools.field.samplesMs',
        defaultValue: '100, 120, 110, 130, 95',
        placeholderKey: 'pages.tools.placeholder.samplesMs',
        hintKey: 'pages.tools.hint.samplesMs',
        required: true,
        wide: true,
        mono: true,
        rows: 2,
      },
    ],
    run: (values) => api.rttEstimate(parseRttSamples(textValue(values, 'samplesMs'))),
  },
  {
    id: 'bandwidth-estimate',
    category: 'algorithm',
    icon: 'bandwidth',
    titleKey: 'pages.tools.bandwidthEstimate.title',
    descriptionKey: 'pages.tools.bandwidthEstimate.desc',
    commands: ['bandwidth_estimate'],
    fields: [
      {
        name: 'samples',
        kind: 'textarea',
        labelKey: 'pages.tools.field.bandwidthSamples',
        defaultValue: '100000,100\n200000,100\n50000,100',
        placeholderKey: 'pages.tools.placeholder.bandwidthSamples',
        hintKey: 'pages.tools.hint.bandwidthSamples',
        required: true,
        wide: true,
        mono: true,
        rows: 3,
      },
    ],
    run: (values) => api.bandwidthEstimate(parseBandwidthSamples(textValue(values, 'samples'))),
  },
  {
    id: 'adaptive-control-report',
    category: 'algorithm',
    icon: 'control',
    titleKey: 'pages.tools.adaptiveControlReport.title',
    descriptionKey: 'pages.tools.adaptiveControlReport.desc',
    commands: ['adaptive_control_report'],
    fields: [
      {
        name: 'initialRate',
        kind: 'number',
        labelKey: 'pages.tools.field.initialRate',
        defaultValue: 100000,
        min: 1,
        step: 1000,
      },
      {
        name: 'samples',
        kind: 'textarea',
        labelKey: 'pages.tools.field.adaptiveSamples',
        defaultValue:
          '100000,100,10,false\n200000,100,10,false\n200000,100,10,false\n0,0,10,true\n150000,100,12,false',
        placeholderKey: 'pages.tools.placeholder.adaptiveSamples',
        hintKey: 'pages.tools.hint.adaptiveSamples',
        required: true,
        wide: true,
        mono: true,
        rows: 5,
      },
    ],
    run: (values) =>
      api.adaptiveControlReport(
        parseAdaptiveSamples(textValue(values, 'samples')),
        numberValue(values, 'initialRate'),
      ),
  },
  {
    id: 'adaptive-window-demo',
    category: 'algorithm',
    icon: 'window',
    titleKey: 'pages.tools.adaptiveWindowDemo.title',
    descriptionKey: 'pages.tools.adaptiveWindowDemo.desc',
    commands: ['adaptive_window_demo'],
    run: () => api.adaptiveWindowDemo(),
  },
  {
    id: 'drr-demo',
    category: 'algorithm',
    icon: 'drr',
    titleKey: 'pages.tools.drrDemo.title',
    descriptionKey: 'pages.tools.drrDemo.desc',
    commands: ['drr_demo'],
    run: () => api.drrDemo(),
  },
  {
    id: 'buffer-pool-demo',
    category: 'algorithm',
    icon: 'memory',
    titleKey: 'pages.tools.bufferPoolDemo.title',
    descriptionKey: 'pages.tools.bufferPoolDemo.desc',
    commands: ['buffer_pool_demo'],
    run: () => api.bufferPoolDemo(),
  },
  {
    id: 'telemetry-demo',
    category: 'algorithm',
    icon: 'telemetry',
    titleKey: 'pages.tools.telemetryDemo.title',
    descriptionKey: 'pages.tools.telemetryDemo.desc',
    commands: ['telemetry_demo'],
    run: () => api.telemetryDemo(),
  },
  {
    id: 'algorithm-self-test',
    category: 'algorithm',
    icon: 'selfTest',
    titleKey: 'pages.tools.algorithmSelfTest.title',
    descriptionKey: 'pages.tools.algorithmSelfTest.desc',
    commands: ['algorithm_self_test'],
    resultView: 'self-test',
    run: () => api.algorithmSelfTest(),
  },
  {
    id: 'qos-pacer-demo',
    category: 'qos',
    icon: 'pacer',
    titleKey: 'pages.tools.qosPacerDemo.title',
    descriptionKey: 'pages.tools.qosPacerDemo.desc',
    commands: ['qos_pacer_demo'],
    fields: [
      {
        name: 'rate',
        kind: 'number',
        labelKey: 'pages.tools.field.rate',
        defaultValue: 100000,
        min: 1,
        step: 1000,
      },
      {
        name: 'burst',
        kind: 'number',
        labelKey: 'pages.tools.field.burst',
        defaultValue: 10000,
        min: 1,
        step: 1000,
      },
      {
        name: 'chunk',
        kind: 'number',
        labelKey: 'pages.tools.field.chunk',
        defaultValue: 10000,
        min: 0,
        step: 1000,
      },
    ],
    run: (values) =>
      api.qosPacerDemo({
        rate: numberValue(values, 'rate'),
        burst: numberValue(values, 'burst'),
        chunk: numberValue(values, 'chunk'),
      }),
  },
  {
    id: 'qos-shared-pacer-demo',
    category: 'qos',
    icon: 'pacer',
    titleKey: 'pages.tools.qosSharedPacerDemo.title',
    descriptionKey: 'pages.tools.qosSharedPacerDemo.desc',
    commands: ['qos_shared_pacer_demo'],
    fields: [
      {
        name: 'initialRate',
        kind: 'number',
        labelKey: 'pages.tools.field.initialRate',
        defaultValue: 100000,
        min: 1,
        step: 1000,
      },
      {
        name: 'initialBurst',
        kind: 'number',
        labelKey: 'pages.tools.field.initialBurst',
        defaultValue: 4000,
        min: 1,
        step: 1000,
      },
      {
        name: 'newRate',
        kind: 'number',
        labelKey: 'pages.tools.field.newRate',
        defaultValue: 10000000,
        min: 1,
        step: 1000000,
      },
      {
        name: 'newBurst',
        kind: 'number',
        labelKey: 'pages.tools.field.newBurst',
        defaultValue: 10000,
        min: 1,
        step: 1000,
      },
      {
        name: 'chunk',
        kind: 'number',
        labelKey: 'pages.tools.field.chunk',
        defaultValue: 3000,
        min: 0,
        step: 1000,
      },
    ],
    run: (values) =>
      api.qosSharedPacerDemo({
        initialRate: numberValue(values, 'initialRate'),
        initialBurst: numberValue(values, 'initialBurst'),
        newRate: numberValue(values, 'newRate'),
        newBurst: numberValue(values, 'newBurst'),
        chunk: numberValue(values, 'chunk'),
      }),
  },
  {
    id: 'qos-priority-demo',
    category: 'qos',
    icon: 'priority',
    titleKey: 'pages.tools.qosPriorityDemo.title',
    descriptionKey: 'pages.tools.qosPriorityDemo.desc',
    commands: ['qos_priority_demo'],
    run: () => api.qosPriorityDemo(),
  },
  {
    id: 'qos-adaptive-pacer-demo',
    category: 'qos',
    icon: 'control',
    titleKey: 'pages.tools.qosAdaptivePacerDemo.title',
    descriptionKey: 'pages.tools.qosAdaptivePacerDemo.desc',
    commands: ['qos_adaptive_pacer_demo'],
    run: () => api.qosAdaptivePacerDemo(),
  },
  {
    id: 'qos-self-test',
    category: 'qos',
    icon: 'selfTest',
    titleKey: 'pages.tools.qosSelfTest.title',
    descriptionKey: 'pages.tools.qosSelfTest.desc',
    commands: ['qos_self_test'],
    resultView: 'self-test',
    run: () => api.qosSelfTest(),
  },
  {
    id: 'data-compress',
    category: 'data',
    icon: 'compress',
    titleKey: 'pages.tools.dataCompress.title',
    descriptionKey: 'pages.tools.dataCompress.desc',
    commands: ['data_compress'],
    resultView: 'compression',
    fields: [
      {
        name: 'data',
        kind: 'textarea',
        labelKey: 'pages.tools.field.data',
        defaultValue: 'string-bag compression payload '.repeat(20).trim(),
        required: true,
        wide: true,
        rows: 4,
      },
      {
        name: 'algo',
        kind: 'select',
        labelKey: 'pages.tools.field.algo',
        defaultValue: 'gzip',
        options: [
          { value: 'gzip', labelKey: 'pages.tools.option.gzip' },
          { value: 'deflate', labelKey: 'pages.tools.option.deflate' },
        ],
      },
      {
        name: 'level',
        kind: 'number',
        labelKey: 'pages.tools.field.level',
        defaultValue: 6,
        min: 1,
        max: 9,
        step: 1,
      },
      {
        name: 'minSize',
        kind: 'number',
        labelKey: 'pages.tools.field.minSize',
        defaultValue: 64,
        min: 0,
        step: 1,
      },
    ],
    run: (values) =>
      api.dataCompress({
        data: textValue(values, 'data'),
        algo: textValue(values, 'algo') || undefined,
        level: numberValue(values, 'level'),
        minSize: numberValue(values, 'minSize'),
      }),
  },
  {
    id: 'data-coalesce-demo',
    category: 'data',
    icon: 'coalesce',
    titleKey: 'pages.tools.dataCoalesceDemo.title',
    descriptionKey: 'pages.tools.dataCoalesceDemo.desc',
    commands: ['data_coalesce_demo'],
    fields: [
      {
        name: 'workers',
        kind: 'number',
        labelKey: 'pages.tools.field.workers',
        defaultValue: 6,
        min: 1,
        max: 32,
        step: 1,
        wide: true,
      },
    ],
    run: (values) => api.dataCoalesceDemo(numberValue(values, 'workers')),
  },
  {
    id: 'data-cache-demo',
    category: 'data',
    icon: 'cache',
    titleKey: 'pages.tools.dataCacheDemo.title',
    descriptionKey: 'pages.tools.dataCacheDemo.desc',
    commands: ['data_cache_demo'],
    fields: [
      {
        name: 'capacity',
        kind: 'number',
        labelKey: 'pages.tools.field.capacity',
        defaultValue: 4,
        min: 0,
        max: 1024,
        step: 1,
      },
      {
        name: 'ttlMs',
        kind: 'number',
        labelKey: 'pages.tools.field.ttlMs',
        defaultValue: 40,
        min: 1,
        max: 5000,
        step: 10,
      },
    ],
    run: (values) =>
      api.dataCacheDemo({
        capacity: numberValue(values, 'capacity'),
        ttlMs: numberValue(values, 'ttlMs'),
      }),
  },
  {
    id: 'data-self-test',
    category: 'data',
    icon: 'selfTest',
    titleKey: 'pages.tools.dataSelfTest.title',
    descriptionKey: 'pages.tools.dataSelfTest.desc',
    commands: ['data_self_test'],
    resultView: 'self-test',
    run: () => api.dataSelfTest(),
  },
  {
    id: 'kcp-echo-demo',
    category: 'transport',
    icon: 'kcp',
    titleKey: 'pages.tools.kcpEchoDemo.title',
    descriptionKey: 'pages.tools.kcpEchoDemo.desc',
    commands: ['kcp_echo_demo'],
    resultView: 'kcp',
    fields: [
      {
        name: 'payload',
        kind: 'text',
        labelKey: 'pages.tools.field.payload',
        defaultValue: 'hello nest kcp from string-bag',
        wide: true,
        mono: true,
      },
      {
        name: 'conv',
        kind: 'number',
        labelKey: 'pages.tools.field.conv',
        defaultValue: 287454020,
        hintKey: 'pages.tools.hint.conv',
        min: 0,
        max: 4294967295,
        step: 1,
      },
      {
        name: 'fast',
        kind: 'switch',
        labelKey: 'pages.tools.field.fast',
        defaultValue: true,
      },
    ],
    run: (values) =>
      api.kcpEchoDemo({
        payload: textValue(values, 'payload') || undefined,
        conv: numberValue(values, 'conv'),
        fast: booleanValue(values, 'fast'),
      }),
  },
  {
    id: 'socket-demo',
    category: 'transport',
    icon: 'socket',
    titleKey: 'pages.tools.socketDemo.title',
    descriptionKey: 'pages.tools.socketDemo.desc',
    commands: ['socket_demo'],
    resultView: 'socket',
    fields: [
      {
        name: 'preset',
        kind: 'select',
        labelKey: 'pages.tools.field.preset',
        defaultValue: 'low_latency',
        wide: true,
        options: [
          { value: 'default', labelKey: 'pages.tools.option.socketDefault' },
          { value: 'low_latency', labelKey: 'pages.tools.option.socketLowLatency' },
          { value: 'throughput', labelKey: 'pages.tools.option.socketThroughput' },
          { value: 'custom', labelKey: 'pages.tools.option.socketCustom' },
        ],
      },
    ],
    run: (values) => api.socketDemo(textValue(values, 'preset') || undefined),
  },
];

export function getToolsByCategory(category: ToolCategoryId): ToolDefinition[] {
  return TOOLS.filter((tool) => tool.category === category);
}

export function getCategoryCommandCount(category: ToolCategoryId): number {
  const genericCount = TOOLS.filter((tool) => tool.category === category).reduce(
    (total, tool) => total + tool.commands.length,
    0,
  );
  return category === 'network' ? genericCount + HTTP_COMMANDS.length : genericCount;
}

export const TOTAL_TOOL_COMMANDS =
  TOOLS.reduce((total, tool) => total + tool.commands.length, 0) + HTTP_COMMANDS.length;
