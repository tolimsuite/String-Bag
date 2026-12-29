export interface TrafficCounters {
  received_bytes: number;
  transmitted_bytes: number;
}

export interface TrafficSeries {
  rate: number;
  peak: number;
  total: number;
  history: number[];
}

export const TRAFFIC_HISTORY_LENGTH = 32;

export function createTrafficSeries(): TrafficSeries {
  return {
    rate: 0,
    peak: 0,
    total: 0,
    history: Array.from({ length: TRAFFIC_HISTORY_LENGTH }, () => 0),
  };
}

export function nextTrafficSeries(
  current: TrafficSeries,
  rate: number,
  total: number,
): TrafficSeries {
  return {
    rate,
    peak: Math.max(current.peak, rate),
    total,
    history: [...current.history.slice(1), rate],
  };
}
