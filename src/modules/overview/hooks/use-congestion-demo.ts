import { isTauriRuntime } from '@/requests';
import { useEffect, useState } from 'react';

import type { CongestionDemo } from '../model';
import { getCongestionDemo } from '../requests';

const POLL_INTERVAL_MS = 15000;

export function useCongestionDemo(): CongestionDemo[] | null {
  const [demos, setDemos] = useState<CongestionDemo[] | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }
    let cancelled = false;

    const load = async () => {
      try {
        const next = await getCongestionDemo();
        if (!cancelled) {
          setDemos(next);
        }
      } catch {
        if (!cancelled) {
          setDemos(null);
        }
      }
    };

    void load();
    const timer = window.setInterval(() => void load(), POLL_INTERVAL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, []);

  return demos;
}
