import { isTauriRuntime } from '@/requests';
import { useEffect, useState } from 'react';

import type { ServiceHealth } from '../model';
import { getNestExtended, getQueenExtended, getTrochilusXtcp } from '../requests';

const POLL_INTERVAL_MS = 4000;

const INITIAL_SERVICES: ServiceHealth[] = [
  { key: 'nest', name: 'nest', language: 'C', ok: null, latency_ms: null },
  { key: 'trochilus', name: 'trochilus', language: 'C++', ok: null, latency_ms: null },
  { key: 'queen', name: 'queen', language: 'Rust', ok: null, latency_ms: null },
];

async function measure<T>(
  probe: () => Promise<T>,
  isOk: (report: T) => boolean,
): Promise<{ ok: boolean; latency_ms: number | null }> {
  const started = performance.now();
  try {
    const report = await probe();
    return { ok: isOk(report), latency_ms: performance.now() - started };
  } catch {
    return { ok: false, latency_ms: null };
  }
}

async function collectServices(): Promise<ServiceHealth[]> {
  const [nest, trochilus, queen] = await Promise.all([
    measure(getNestExtended, (report) => report.msquic_self_test_ok && report.netfast_self_test_ok),
    measure(getTrochilusXtcp, (report) => report.self_test_ok),
    measure(
      getQueenExtended,
      (report) =>
        report.kcp_io_fast_nodelay &&
        report.tquic_ranges_ok &&
        report.tquic_window_ok &&
        report.tquic_timer_ok &&
        report.quiche_ranges_ok &&
        report.quiche_flow_ok &&
        report.quiche_minmax_ok &&
        report.quiche_buffers_ok &&
        report.quiche_rand_ok,
    ),
  ]);
  return [
    { ...INITIAL_SERVICES[0], ...nest },
    { ...INITIAL_SERVICES[1], ...trochilus },
    { ...INITIAL_SERVICES[2], ...queen },
  ];
}

export function useServiceHealth(): ServiceHealth[] {
  const [services, setServices] = useState<ServiceHealth[]>(INITIAL_SERVICES);

  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }
    let cancelled = false;
    let timer: number | undefined;

    const tick = async () => {
      const next = await collectServices();
      if (cancelled) {
        return;
      }
      setServices(next);
      timer = window.setTimeout(() => void tick(), POLL_INTERVAL_MS);
    };

    void tick();
    return () => {
      cancelled = true;
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
    };
  }, []);

  return services;
}
