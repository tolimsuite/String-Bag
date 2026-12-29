import { callCommand } from '@/requests';

import type { AdaptiveWindowStats, MetricsSnapshot, TrafficSnapshot } from './model';

export function getTrafficSnapshot(): Promise<TrafficSnapshot> {
  return callCommand<TrafficSnapshot>('overview_snapshot');
}

export function getMetricsSnapshot(): Promise<MetricsSnapshot> {
  return callCommand<MetricsSnapshot>('metrics_snapshot');
}

export function getAdaptiveWindowStats(): Promise<AdaptiveWindowStats | null> {
  return callCommand<AdaptiveWindowStats | null>('adaptive_window_stats');
}
