import { KeyValuePanel, SurfaceCard } from '@/components';
import type { KeyValueItem } from '@/components';
import { useTranslation } from '@/locales';
import { formatBytes, formatLatency } from '@/utils';
import {
  ApiOutlined,
  DashboardOutlined,
  DatabaseOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import type { ReactElement } from 'react';

import {
  formatCount,
  windowStateKind,
  type AdaptiveWindowStats,
  type MetricsSnapshot,
  type TrafficSnapshot,
} from '../model';
import useStyles from '../style';

function bytesLabel(value: number | undefined): string {
  if (value === undefined || !Number.isFinite(value)) {
    return '—';
  }
  return formatBytes(value);
}

interface EnginePanelProps {
  snapshot: TrafficSnapshot | null;
  metrics: MetricsSnapshot | null;
  adaptive: AdaptiveWindowStats | null;
}

export function EnginePanel({
  snapshot,
  metrics,
  adaptive,
}: EnginePanelProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();

  const pool = snapshot?.pool;
  const poolItems: KeyValueItem[] = [
    { label: t('pages.traffic.engine.poolIdle'), value: formatCount(pool?.idle) },
    { label: t('pages.traffic.engine.poolIdleHosts'), value: formatCount(pool?.idle_hosts) },
    { label: t('pages.traffic.engine.poolHits'), value: formatCount(pool?.hits) },
    { label: t('pages.traffic.engine.poolMisses'), value: formatCount(pool?.misses) },
    { label: t('pages.traffic.engine.poolCreated'), value: formatCount(pool?.created) },
    { label: t('pages.traffic.engine.poolEvicted'), value: formatCount(pool?.evicted) },
    { label: t('pages.traffic.engine.poolExpired'), value: formatCount(pool?.expired) },
  ];

  const counters = metrics?.counters;
  const metricItems: KeyValueItem[] = [
    { label: t('pages.traffic.engine.metricRequests'), value: formatCount(counters?.requests) },
    {
      label: t('pages.traffic.engine.metricResponses'),
      value: formatCount(counters?.responses),
    },
    {
      label: t('pages.traffic.engine.metricErrors'),
      value: formatCount(counters?.errors),
      tone: counters?.errors ? 'danger' : 'default',
    },
    {
      label: t('pages.traffic.engine.metricCacheHits'),
      value: formatCount(counters?.cache_hits),
    },
    {
      label: t('pages.traffic.engine.metricCoalesced'),
      value: formatCount(counters?.coalesced),
    },
    {
      label: t('pages.traffic.engine.metricBytesSent'),
      value: bytesLabel(counters?.bytes_sent),
    },
    {
      label: t('pages.traffic.engine.metricBytesReceived'),
      value: bytesLabel(counters?.bytes_received),
    },
  ];

  let stateText = '—';
  if (adaptive) {
    const kind = windowStateKind(adaptive.state);
    if (kind === 'slowStart') {
      stateText = t('pages.traffic.engine.stateSlowStart');
    } else if (kind === 'steady') {
      stateText = t('pages.traffic.engine.stateSteady');
    } else {
      stateText = adaptive.state;
    }
  }

  const windowItems: KeyValueItem[] = [
    { label: t('pages.traffic.engine.windowCurrent'), value: formatCount(adaptive?.window) },
    {
      label: t('pages.traffic.engine.windowRange'),
      value: adaptive
        ? `${formatCount(adaptive.min_window)} – ${formatCount(adaptive.max_window)}`
        : '—',
    },
    { label: t('pages.traffic.engine.windowState'), value: stateText },
    {
      label: t('pages.traffic.engine.windowSrtt'),
      value: adaptive ? formatLatency(adaptive.srtt_ms) : '—',
    },
    {
      label: t('pages.traffic.engine.windowInFlight'),
      value: adaptive
        ? `${formatCount(adaptive.in_flight)} / ${formatCount(adaptive.waiting)}`
        : '—',
    },
    {
      label: t('pages.traffic.engine.windowSuccesses'),
      value: formatCount(adaptive?.successes),
    },
    {
      label: t('pages.traffic.engine.windowFailures'),
      value: formatCount(adaptive?.failures),
      tone: adaptive && adaptive.failures > 0 ? 'danger' : 'default',
    },
  ];

  return (
    <SurfaceCard className={styles.hoverCard}>
      <div className={styles.cardHeader}>
        <div className={styles.cardTitleGroup}>
          <span className={styles.cardTitle}>
            <DashboardOutlined className={styles.titleIcon} />
            {t('pages.traffic.engine.title')}
          </span>
        </div>
      </div>

      <div className={styles.engineGrid}>
        <section className={styles.engineSection}>
          <div className={styles.engineSectionHeader}>
            <DatabaseOutlined className={styles.engineSectionIcon} />
            <span className={styles.engineSectionTitle}>
              {t('pages.traffic.engine.pool')}
            </span>
          </div>
          <KeyValuePanel items={poolItems} />
        </section>

        <section className={styles.engineSection}>
          <div className={styles.engineSectionHeader}>
            <ApiOutlined className={styles.engineSectionIcon} />
            <span className={styles.engineSectionTitle}>
              {t('pages.traffic.engine.metrics')}
            </span>
          </div>
          <KeyValuePanel items={metricItems} />
        </section>

        <section className={styles.engineSection}>
          <div className={styles.engineSectionHeader}>
            <ThunderboltOutlined className={styles.engineSectionIcon} />
            <span className={styles.engineSectionTitle}>
              {t('pages.traffic.engine.window')}
            </span>
          </div>
          <KeyValuePanel items={windowItems} />
        </section>
      </div>
    </SurfaceCard>
  );
}
