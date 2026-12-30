import { useTrafficMeter } from '@/hooks/use-traffic-meter';
import { useTranslation } from '@/locales';
import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import { App } from 'antd';
import { useCallback, useEffect, useRef, useState } from 'react';

import type { AccelerationInfo, OverviewSnapshot, ToggleAccelerationResult } from '../model';
import {
  elevateAcceleration as requestElevation,
  getOverviewSnapshot,
  startAcceleration,
  stopAcceleration,
} from '../requests';

const POLL_INTERVAL_MS = 1000;

export function useOverview() {
  const t = useTranslation();
  const { message } = App.useApp();
  const [snapshot, setSnapshot] = useState<OverviewSnapshot | null>(null);
  const [connected, setConnected] = useState(false);
  const [toggling, setToggling] = useState(false);
  const [elevating, setElevating] = useState(false);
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

  const applyInfo = useCallback((info: AccelerationInfo) => {
    const current = snapshotRef.current;
    if (current) {
      const next = { ...current, acceleration: info };
      snapshotRef.current = next;
      setSnapshot(next);
    }
  }, []);

  const toggleAcceleration = useCallback(async (): Promise<ToggleAccelerationResult> => {
    if (!isTauriRuntime()) {
      return { info: null, error: null };
    }
    const active = snapshotRef.current?.acceleration.active ?? false;
    setToggling(true);
    try {
      const info = active ? await stopAcceleration() : await startAcceleration();
      applyInfo(info);
      if (!info.active) {
        message.success(t('pages.overview.status.stoppedDone'));
        return { info, error: null };
      }
      const speedup = info.optimization.benchmark?.speedup_percent ?? 0;
      const speedText = speedup > 0 ? speedup.toFixed(0) : null;
      if (info.pending_authorization) {
        message.warning(
          t('pages.overview.status.startedPending', {
            value: speedText ?? '0',
            count: info.failed + info.unsupported,
          }),
        );
      } else if (info.failed > 0) {
        message.warning(
          speedText
            ? t('pages.overview.status.startedPartialWithSpeedup', {
                applied: info.applied,
                failed: info.failed,
                value: speedText,
              })
            : t('pages.overview.status.startedPartial', {
                applied: info.applied,
                failed: info.failed,
              }),
        );
      } else if (speedText) {
        message.success(
          t('pages.overview.status.startedWithSpeedup', { value: speedText }),
        );
      } else {
        message.success(t('pages.overview.status.started'));
      }
      return { info, error: null };
    } catch (error) {
      const errorMessage = getErrorMessage(error);
      message.error(errorMessage);
      return { info: null, error: errorMessage };
    } finally {
      setToggling(false);
    }
  }, [applyInfo, message, t]);

  const elevateAcceleration = useCallback(async () => {
    if (!isTauriRuntime() || elevating) {
      return;
    }
    setElevating(true);
    try {
      const info = await requestElevation();
      applyInfo(info);
      const speedup = info.optimization.benchmark?.speedup_percent ?? 0;
      if (speedup > 0) {
        message.success(
          t('pages.overview.status.elevatedWithSpeedup', {
            applied: info.applied,
            value: speedup.toFixed(0),
          }),
        );
      } else {
        message.success(t('pages.overview.status.elevated', { applied: info.applied }));
      }
    } catch (error) {
      message.error(getErrorMessage(error));
    } finally {
      setElevating(false);
    }
  }, [applyInfo, elevating, message, t]);

  return {
    snapshot,
    connected,
    toggling,
    elevating,
    toggleAcceleration,
    elevateAcceleration,
    upload,
    download,
  };
}
