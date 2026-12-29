import { callCommand } from '@/requests';

import type {
  AdaptivePacerReport,
  AdaptiveReport,
  AdaptiveWindowDemo,
  AdaptiveWindowStats,
  AlgorithmSelfTest,
  BandwidthReport,
  BandwidthSample,
  BufferPoolReport,
  CacheClearReport,
  ClientConfigReport,
  CoalesceReport,
  CompressionReport,
  CongestionDemo,
  DataCacheReport,
  DataSelfTest,
  DeliverySampleInput,
  DialReport,
  DrrReport,
  HttpHeader,
  HttpResponse,
  KcpEchoReport,
  MetricsSnapshot,
  NestExtendedReport,
  NestVersions,
  PacerReport,
  PoolStats,
  PreconnectReport,
  PriorityReport,
  ProbeReport,
  QueenExtendedReport,
  QueenKcpReport,
  QueenQuicReport,
  QosSelfTest,
  ResolverReport,
  RttReport,
  SharedPacerReport,
  SocketDemoReport,
  TelemetryReport,
  ThroughputReport,
  TlsReport,
  TrochilusEchoReport,
  TrochilusXtcpReport,
  UrlReport,
  VendorSelfCheck,
  VendorVersions,
} from './model';

function withArgs(entries: Record<string, unknown>): Record<string, unknown> {
  const args: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(entries)) {
    if (value !== undefined) {
      args[key] = value;
    }
  }
  return args;
}

export function tcpProbe(params: {
  target: string;
  attempts?: number;
  intervalMs?: number;
  timeoutMs?: number;
}): Promise<ProbeReport> {
  return callCommand<ProbeReport>('tcp_probe', withArgs(params));
}

export function loopbackThroughput(params: {
  bytes?: number;
  chunkBytes?: number;
}): Promise<ThroughputReport> {
  return callCommand<ThroughputReport>('loopback_throughput', withArgs(params));
}

export function defaultGateway(): Promise<string | null> {
  return callCommand<string | null>('default_gateway');
}

export function resolveTarget(target: string): Promise<string[]> {
  return callCommand<string[]>('resolve_target', { target });
}

export function connectLatency(addr: string, timeoutMs?: number): Promise<number> {
  return callCommand<number>('connect_latency', withArgs({ addr, timeoutMs }));
}

export function vendorVersions(): Promise<VendorVersions> {
  return callCommand<VendorVersions>('vendor_versions');
}

export function vendorLinkedVersions(): Promise<VendorVersions> {
  return callCommand<VendorVersions>('vendor_linked_versions');
}

export function vendorSelfCheck(): Promise<VendorSelfCheck> {
  return callCommand<VendorSelfCheck>('vendor_self_check');
}

export function nestVersions(): Promise<NestVersions> {
  return callCommand<NestVersions>('nest_versions');
}

export function nestExtended(): Promise<NestExtendedReport> {
  return callCommand<NestExtendedReport>('nest_extended');
}

export function trochilusXtcp(): Promise<TrochilusXtcpReport> {
  return callCommand<TrochilusXtcpReport>('trochilus_xtcp');
}

export function trochilusEcho(input?: string): Promise<TrochilusEchoReport> {
  return callCommand<TrochilusEchoReport>('trochilus_echo', withArgs({ input }));
}

export function queenExtended(): Promise<QueenExtendedReport> {
  return callCommand<QueenExtendedReport>('queen_extended');
}

export function queenCongestionAlgorithms(): Promise<string[]> {
  return callCommand<string[]>('queen_congestion_algorithms');
}

export function queenCongestionDemo(): Promise<CongestionDemo[]> {
  return callCommand<CongestionDemo[]>('queen_congestion_demo');
}

export function queenQuicVendors(): Promise<QueenQuicReport> {
  return callCommand<QueenQuicReport>('queen_quic_vendors');
}

export function queenKcpDemo(payload?: string): Promise<QueenKcpReport> {
  return callCommand<QueenKcpReport>('queen_kcp_demo', withArgs({ payload }));
}

export function parseUrl(url: string, join?: string): Promise<UrlReport> {
  return callCommand<UrlReport>('parse_url', withArgs({ url, join }));
}

export function httpGet(url: string, headers?: HttpHeader[]): Promise<HttpResponse> {
  return callCommand<HttpResponse>('http_get', withArgs({ url, headers }));
}

export function httpPost(
  url: string,
  body: string,
  contentType?: string,
  headers?: HttpHeader[],
): Promise<HttpResponse> {
  return callCommand<HttpResponse>(
    'http_post',
    withArgs({ url, body, contentType, headers }),
  );
}

export function httpHead(url: string): Promise<HttpResponse> {
  return callCommand<HttpResponse>('http_head', { url });
}

export function httpRequest(params: {
  method: string;
  url: string;
  headers?: HttpHeader[];
  body?: string;
  timeoutMs?: number;
}): Promise<HttpResponse> {
  return callCommand<HttpResponse>('http_request', withArgs(params));
}

export function clientConfig(): Promise<ClientConfigReport> {
  return callCommand<ClientConfigReport>('client_config');
}

export function poolStats(): Promise<PoolStats> {
  return callCommand<PoolStats>('pool_stats');
}

export function clearCache(): Promise<CacheClearReport> {
  return callCommand<CacheClearReport>('clear_cache');
}

export function adaptiveWindowStats(): Promise<AdaptiveWindowStats | null> {
  return callCommand<AdaptiveWindowStats | null>('adaptive_window_stats');
}

export function metricsSnapshot(): Promise<MetricsSnapshot> {
  return callCommand<MetricsSnapshot>('metrics_snapshot');
}

export function preconnect(params: {
  host: string;
  port: number;
  count?: number;
  scheme?: string;
}): Promise<PreconnectReport> {
  return callCommand<PreconnectReport>('preconnect', withArgs(params));
}

export function resolveHost(params: {
  host: string;
  port: number;
  cacheTtlMs?: number;
}): Promise<ResolverReport> {
  return callCommand<ResolverReport>('resolve_host', withArgs(params));
}

export function dialerDemo(params: {
  host: string;
  port: number;
  preferIpv6?: boolean;
}): Promise<DialReport> {
  return callCommand<DialReport>('dialer_demo', withArgs(params));
}

export function tlsInfo(): Promise<TlsReport> {
  return callCommand<TlsReport>('tls_info');
}

export function rttEstimate(samplesMs: number[]): Promise<RttReport> {
  return callCommand<RttReport>('rtt_estimate', { samplesMs });
}

export function bandwidthEstimate(samples: BandwidthSample[]): Promise<BandwidthReport> {
  return callCommand<BandwidthReport>('bandwidth_estimate', { samples });
}

export function adaptiveControlReport(
  samples: DeliverySampleInput[],
  initialRate?: number,
): Promise<AdaptiveReport> {
  return callCommand<AdaptiveReport>(
    'adaptive_control_report',
    withArgs({ samples, initialRate }),
  );
}

export function adaptiveWindowDemo(): Promise<AdaptiveWindowDemo> {
  return callCommand<AdaptiveWindowDemo>('adaptive_window_demo');
}

export function drrDemo(): Promise<DrrReport> {
  return callCommand<DrrReport>('drr_demo');
}

export function bufferPoolDemo(): Promise<BufferPoolReport> {
  return callCommand<BufferPoolReport>('buffer_pool_demo');
}

export function telemetryDemo(): Promise<TelemetryReport> {
  return callCommand<TelemetryReport>('telemetry_demo');
}

export function algorithmSelfTest(): Promise<AlgorithmSelfTest> {
  return callCommand<AlgorithmSelfTest>('algorithm_self_test');
}

export function qosPacerDemo(params: {
  rate?: number;
  burst?: number;
  chunk?: number;
}): Promise<PacerReport> {
  return callCommand<PacerReport>('qos_pacer_demo', withArgs(params));
}

export function qosSharedPacerDemo(params: {
  initialRate?: number;
  initialBurst?: number;
  newRate?: number;
  newBurst?: number;
  chunk?: number;
}): Promise<SharedPacerReport> {
  return callCommand<SharedPacerReport>('qos_shared_pacer_demo', withArgs(params));
}

export function qosPriorityDemo(): Promise<PriorityReport> {
  return callCommand<PriorityReport>('qos_priority_demo');
}

export function qosAdaptivePacerDemo(): Promise<AdaptivePacerReport> {
  return callCommand<AdaptivePacerReport>('qos_adaptive_pacer_demo');
}

export function qosSelfTest(): Promise<QosSelfTest> {
  return callCommand<QosSelfTest>('qos_self_test');
}

export function dataCompress(params: {
  data: string;
  algo?: string;
  level?: number;
  minSize?: number;
}): Promise<CompressionReport> {
  return callCommand<CompressionReport>('data_compress', withArgs(params));
}

export function dataCoalesceDemo(workers?: number): Promise<CoalesceReport> {
  return callCommand<CoalesceReport>('data_coalesce_demo', withArgs({ workers }));
}

export function dataCacheDemo(params: {
  capacity?: number;
  ttlMs?: number;
}): Promise<DataCacheReport> {
  return callCommand<DataCacheReport>('data_cache_demo', withArgs(params));
}

export function dataSelfTest(): Promise<DataSelfTest> {
  return callCommand<DataSelfTest>('data_self_test');
}

export function kcpEchoDemo(params: {
  payload?: string;
  conv?: number;
  fast?: boolean;
}): Promise<KcpEchoReport> {
  return callCommand<KcpEchoReport>('kcp_echo_demo', withArgs(params));
}

export function socketDemo(preset?: string): Promise<SocketDemoReport> {
  return callCommand<SocketDemoReport>('socket_demo', withArgs({ preset }));
}
