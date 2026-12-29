import { callCommand } from '@/requests';

import type { MetricsSnapshot, RequestsSnapshot } from './model';

export function getRequestsSnapshot(): Promise<RequestsSnapshot> {
  return callCommand<RequestsSnapshot>('overview_snapshot');
}

export function getMetricsSnapshot(): Promise<MetricsSnapshot> {
  return callCommand<MetricsSnapshot>('metrics_snapshot');
}
