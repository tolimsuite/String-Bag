import { isTauriRuntime } from '@/requests';
import { useCallback, useEffect, useRef, useState } from 'react';

import type { TuningSummary } from '../model';
import { getTunables, getTuningProfiles } from '../requests';

const POLL_INTERVAL_MS = 15000;

export function useTuningSummary() {
  const [summary, setSummary] = useState<TuningSummary | null>(null);
  const [loading, setLoading] = useState(false);
  const requestIdRef = useRef(0);

  const load = useCallback(async () => {
    if (!isTauriRuntime()) {
      return;
    }
    const requestId = requestIdRef.current + 1;
    requestIdRef.current = requestId;
    setLoading(true);
    try {
      const [tunables, profiles] = await Promise.all([getTunables(), getTuningProfiles()]);
      if (requestId !== requestIdRef.current) {
        return;
      }
      setSummary({
        supported: tunables.filter((item) => item.supported).length,
        total: tunables.length,
        profiles: profiles.length,
      });
    } catch {
      if (requestId === requestIdRef.current) {
        setSummary(null);
      }
    } finally {
      if (requestId === requestIdRef.current) {
        setLoading(false);
      }
    }
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }
    void load();
    const timer = window.setInterval(() => void load(), POLL_INTERVAL_MS);
    return () => window.clearInterval(timer);
  }, [load]);

  return { summary, loading, reload: load };
}
