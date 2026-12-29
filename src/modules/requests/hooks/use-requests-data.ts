import { useTrafficMeter } from '@/hooks/use-traffic-meter';
import { isTauriRuntime } from '@/requests';
import { useCallback, useEffect, useState } from 'react';

import type { MetricsSnapshot, RequestsSnapshot } from '../model';
import { getMetricsSnapshot, getRequestsSnapshot } from '../requests';

const POLL_INTERVAL_MS = 1000;

export function useRequestsData() {
  const [snapshot, setSnapshot] = useState<RequestsSnapshot | null>(null);
  const [metrics, setMetrics] = useState<MetricsSnapshot | null>(null);
  const [connected, setConnected] = useState(false);
  const [refreshKey, setRefreshKey] = useState(0);
  const { upload, download, push: pushTraffic } = useTrafficMeter();

  useEffect(() => {
    if (!isTauriRuntime()) {
      setConnected(false);
      return;
    }

    let cancelled = false;
    let timer: number | undefined;

    const tick = async () => {
      try {
        const next = await getRequestsSnapshot();
        if (cancelled) {
          return;
        }
        setSnapshot(next);
        setConnected(true);
        pushTraffic(next.traffic);
        try {
          const nextMetrics = await getMetricsSnapshot();
          if (!cancelled) {
            setMetrics(nextMetrics);
          }
        } catch {
          if (!cancelled) {
            setMetrics(null);
          }
        }
      } catch {
        if (!cancelled) {
          setConnected(false);
        }
      } finally {
        if (!cancelled) {
          timer = window.setTimeout(() => void tick(), POLL_INTERVAL_MS);
        }
      }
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
    setRefreshKey((value) => value + 1);
  }, []);

  return { snapshot, metrics, connected, upload, download, refresh };
}
