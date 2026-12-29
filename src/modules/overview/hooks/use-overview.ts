import { useTrafficMeter } from '@/hooks/use-traffic-meter';
import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import { useCallback, useEffect, useRef, useState } from 'react';

import type { OverviewSnapshot, ToggleAccelerationResult } from '../model';
import { getOverviewSnapshot, startAcceleration, stopAcceleration } from '../requests';

const POLL_INTERVAL_MS = 1000;

export function useOverview() {
  const [snapshot, setSnapshot] = useState<OverviewSnapshot | null>(null);
  const [connected, setConnected] = useState(false);
  const [toggling, setToggling] = useState(false);
  const { upload, download, push: pushTraffic } = useTrafficMeter();
  const snapshotRef = useRef<OverviewSnapshot | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setConnected(false);
      return;
    }

    let cancelled = false;
    let timer: number | undefined;

    const tick = async () => {
      try {
        const next = await getOverviewSnapshot();
        if (cancelled) {
          return;
        }
        snapshotRef.current = next;
        setSnapshot(next);
        setConnected(true);
        pushTraffic(next.traffic);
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
  }, [pushTraffic]);

  const toggleAcceleration = useCallback(async (): Promise<ToggleAccelerationResult> => {
    if (!isTauriRuntime()) {
      return { info: null, error: null };
    }
    const active = snapshotRef.current?.acceleration.active ?? false;
    setToggling(true);
    try {
      const info = active ? await stopAcceleration() : await startAcceleration();
      const current = snapshotRef.current;
      if (current) {
        const next = { ...current, acceleration: info };
        snapshotRef.current = next;
        setSnapshot(next);
      }
      return { info, error: null };
    } catch (error) {
      return { info: null, error: getErrorMessage(error) };
    } finally {
      setToggling(false);
    }
  }, []);

  return { snapshot, connected, toggling, toggleAcceleration, upload, download };
}
