import { useTrafficMeter } from '@/hooks/use-traffic-meter';
import { isTauriRuntime } from '@/requests';
import type { TrafficCounters } from '@/utils';
import { useCallback, useEffect, useRef, useState } from 'react';

import {
  createTrafficHistory,
  type AdaptiveWindowStats,
  type MetricsSnapshot,
  type TrafficSample,
  type TrafficSnapshot,
} from '../model';
import { getAdaptiveWindowStats, getMetricsSnapshot, getTrafficSnapshot } from '../requests';

const POLL_INTERVAL_MS = 1000;
const ADAPTIVE_POLL_EVERY_TICKS = 2;

interface HistoryTracker {
  previous: TrafficCounters | null;
  previousTime: number;
}

export function useTrafficData() {
  const [snapshot, setSnapshot] = useState<TrafficSnapshot | null>(null);
  const [metrics, setMetrics] = useState<MetricsSnapshot | null>(null);
  const [adaptive, setAdaptive] = useState<AdaptiveWindowStats | null>(null);
  const [history, setHistory] = useState<TrafficSample[]>(createTrafficHistory);
  const [connected, setConnected] = useState(false);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [refreshKey, setRefreshKey] = useState(0);
  const { upload, download, push: pushTraffic } = useTrafficMeter();
  const trackerRef = useRef<HistoryTracker>({ previous: null, previousTime: 0 });

  useEffect(() => {
    if (!isTauriRuntime()) {
      setConnected(false);
      setLoading(false);
      setRefreshing(false);
      return undefined;
    }

    let cancelled = false;
    let timer: number | undefined;
    let tickCount = 0;

    const appendSample = (traffic: TrafficCounters) => {
      const tracker = trackerRef.current;
      const now = performance.now();
      let sample: TrafficSample = { down: 0, up: 0 };
      if (tracker.previous) {
        const elapsed = Math.max((now - tracker.previousTime) / 1000, 0.001);
        const down =
          Math.max(traffic.received_bytes - tracker.previous.received_bytes, 0) / elapsed;
        const up =
          Math.max(traffic.transmitted_bytes - tracker.previous.transmitted_bytes, 0) / elapsed;
        sample = { down, up };
      }
      tracker.previous = traffic;
      tracker.previousTime = now;
      setHistory((current) => [...current.slice(1), sample]);
    };

    const tick = async () => {
      const includeAdaptive = tickCount % ADAPTIVE_POLL_EVERY_TICKS === 0;
      tickCount += 1;
      const [overviewResult, metricsResult, adaptiveResult] = await Promise.allSettled([
        getTrafficSnapshot(),
        getMetricsSnapshot(),
        includeAdaptive
          ? getAdaptiveWindowStats()
          : Promise.resolve<AdaptiveWindowStats | null | undefined>(undefined),
      ]);
      if (cancelled) {
        return;
      }

      if (overviewResult.status === 'fulfilled') {
        const next = overviewResult.value;
        setSnapshot(next);
        setConnected(true);
        pushTraffic(next.traffic);
        if (next.traffic) {
          appendSample(next.traffic);
        } else {
          trackerRef.current = { previous: null, previousTime: 0 };
        }
      } else {
        setConnected(false);
      }

      if (metricsResult.status === 'fulfilled') {
        setMetrics(metricsResult.value);
      } else {
        setMetrics(null);
      }

      if (includeAdaptive) {
        setAdaptive(adaptiveResult.status === 'fulfilled' ? (adaptiveResult.value ?? null) : null);
      }

      setLoading(false);
      setRefreshing(false);
      timer = window.setTimeout(() => {
        void tick();
      }, POLL_INTERVAL_MS);
    };

    void tick();
    return () => {
      cancelled = true;
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
    };
  }, [pushTraffic, refreshKey]);

  const refresh = useCallback(() => {
    if (!isTauriRuntime()) {
      return;
    }
    setRefreshing(true);
    setRefreshKey((value) => value + 1);
  }, []);

  return {
    snapshot,
    metrics,
    adaptive,
    history,
    connected,
    loading,
    refreshing,
    upload,
    download,
    refresh,
  };
}
