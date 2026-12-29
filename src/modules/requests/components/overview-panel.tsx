import { Sparkline } from '@/components/sparkline';
import { useTranslation } from '@/locales';
import { formatBytes, formatLatency, formatRate, splitRate } from '@/utils';
import type { TrafficSeries } from '@/utils';
import {
  AimOutlined,
  ApartmentOutlined,
  ArrowDownOutlined,
  ArrowUpOutlined,
  ClusterOutlined,
} from '@ant-design/icons';
import { Empty, Table, theme } from 'antd';
import type { TableProps } from 'antd';
import { useMemo } from 'react';
import type { ReactElement } from 'react';

import {
  ROUTE_MESSAGE_KEYS,
  ROUTE_ORDER,
  aggregateHosts,
  average,
  requestRoute,
  routeCounts,
  type DnsRecord,
  type HostSort,
  type HostSummary,
  type MetricsSnapshot,
  type RequestRecord,
  type RequestRoute,
  type RequestsSnapshot,
} from '../model';
import useStyles from '../style';

const HOST_ROWS = 5;

function formatPercent(value: number | null): string {
  if (value === null || !Number.isFinite(value)) {
    return '—';
  }
  return `${value.toFixed(1)}%`;
}

interface OverviewPanelProps {
  snapshot: RequestsSnapshot | null;
  metrics: MetricsSnapshot | null;
  connected: boolean;
  upload: TrafficSeries;
  download: TrafficSeries;
  requests: RequestRecord[];
  dnsRecords: DnsRecord[];
  hostSort: HostSort;
  onHostSortChange: (sort: HostSort) => void;
}

export function OverviewPanel({
  snapshot,
  metrics,
  connected,
  upload,
  download,
  requests,
  dnsRecords,
  hostSort,
  onHostSortChange,
}: OverviewPanelProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { token } = theme.useToken();

  const routeColors: Record<RequestRoute, string> = {
    new: token.colorPrimary,
    reused: token.colorPrimaryBorder,
    cache: token.colorSuccess,
    coalesced: token.colorWarning,
    error: token.colorError,
  };

  const counts = useMemo(() => routeCounts(requests), [requests]);
  const failedConnections = useMemo(
    () => requests.filter((record) => requestRoute(record) === 'error').length,
    [requests],
  );
  const hosts = useMemo<HostSummary[]>(() => {
    const list = aggregateHosts(requests);
    list.sort((left, right) =>
      hostSort === 'traffic'
        ? right.traffic - left.traffic
        : right.connections - left.connections,
    );
    return list.slice(0, HOST_ROWS);
  }, [hostSort, requests]);

  const trafficAvailable = snapshot?.traffic != null;
  const split = trafficAvailable ? splitRate(download.rate) : { value: '--', unit: '' };
  const requestsTotal = snapshot?.requests_total ?? 0;
  const dnsTotal = snapshot?.dns_queries_total ?? 0;
  const responses = metrics?.counters.responses;
  const histogram = metrics?.histograms.request_ms;
  const httpAvgMs =
    histogram && histogram.summary.count > 0 ? histogram.summary.avg_ms : null;
  const httpRequests = metrics?.counters.requests ?? 0;
  const httpSuccessRate =
    httpRequests > 0 && responses !== undefined ? (responses / httpRequests) * 100 : null;
  const dnsAvg = average(dnsRecords.map((record) => record.elapsed_ms));
  const dnsOk = dnsRecords.filter((record) => record.ok).length;
  const dnsSuccessRate = dnsRecords.length > 0 ? (dnsOk / dnsRecords.length) * 100 : null;

  const columns = useMemo<TableProps<HostSummary>['columns']>(
    () => [
      {
        title: t('pages.requests.hosts.host'),
        dataIndex: 'host',
        key: 'host',
        ellipsis: true,
        render: (host: string) => (
          <span className={styles.hostCell}>
            <span className={styles.hostBadge}>{host.slice(0, 1).toUpperCase()}</span>
            <span className={styles.hostName} title={host}>
              {host}
            </span>
          </span>
        ),
      },
      {
        title: t('pages.requests.hosts.route'),
        dataIndex: 'route',
        key: 'route',
        width: 96,
        render: (route: RequestRoute) => (
          <span className={cx(styles.routeCell, route === 'error' && styles.routeError)}>
            {t(ROUTE_MESSAGE_KEYS[route])}
          </span>
        ),
      },
      {
        title: t('pages.requests.hosts.connections'),
        dataIndex: 'connections',
        key: 'connections',
        width: 72,
        align: 'right',
        render: (value: number) => value.toLocaleString(),
      },
      {
        title: t('pages.requests.hosts.traffic'),
        dataIndex: 'traffic',
        key: 'traffic',
        width: 92,
        align: 'right',
        render: (value: number) => formatBytes(value),
      },
    ],
    [cx, styles, t],
  );

  return (
    <div className={styles.dashboard}>
      <section className={styles.card}>
        <div className={styles.cardHeader}>
          <span className={styles.cardTitle}>
            <AimOutlined className={styles.titleIcon} />
            {t('pages.requests.overview.title')}
          </span>
          <span className={cx(styles.statusPill, !connected && styles.statusPillOffline)}>
            <span className={styles.statusDot} />
            {t(
              connected
                ? 'pages.requests.overview.live'
                : 'pages.requests.overview.offline',
            )}
          </span>
        </div>
        <div className={styles.statGrid}>
          <div className={styles.statTile}>
            <span className={styles.statLabel}>
              {t('pages.requests.overview.activeConnections')}
            </span>
            <span className={styles.statValue}>
              {snapshot ? snapshot.pool.idle.toLocaleString() : '--'}
            </span>
            <span className={styles.statSub}>
              {t('pages.requests.overview.cumulative', {
                value: snapshot ? snapshot.pool.created.toLocaleString() : '--',
              })}
            </span>
          </div>
          <div className={styles.statTile}>
            <span className={styles.statLabel}>{t('pages.requests.overview.httpRequests')}</span>
            <span className={styles.statValue}>{requestsTotal.toLocaleString()}</span>
            <span className={styles.statSub}>
              {t('pages.requests.overview.completed', {
                value: responses === undefined ? '—' : responses.toLocaleString(),
              })}
            </span>
          </div>
          <div className={styles.statTile}>
            <span className={styles.statLabel}>{t('pages.requests.overview.dnsQueries')}</span>
            <span className={styles.statValue}>{dnsTotal.toLocaleString()}</span>
            <span className={styles.statSub}>
              {t('pages.requests.overview.successRate', {
                value: formatPercent(dnsSuccessRate),
              })}
            </span>
          </div>
          <div className={styles.statTile}>
            <span className={styles.statLabel}>
              {t('pages.requests.overview.failedConnections')}
            </span>
            <span className={cx(styles.statValue, styles.statValueDanger)}>
              {failedConnections.toLocaleString()}
            </span>
            <span className={styles.statSub}>{t('pages.requests.overview.retained')}</span>
          </div>
        </div>
      </section>

      <div className={styles.middleRow}>
        <section className={cx(styles.card, styles.throughputCard)}>
          <div className={styles.cardHeader}>
            <span className={styles.cardTitle}>
              <ArrowDownOutlined className={styles.titleIcon} />
              {t('pages.requests.throughput.title')}
            </span>
            <span className={styles.headerHint}>
              {t('pages.requests.throughput.peak', {
                value: trafficAvailable ? formatRate(download.peak) : '--',
              })}
            </span>
          </div>
          <div className={styles.throughputValueRow}>
            <span className={styles.throughputValue}>{split.value}</span>
            {split.unit && <span className={styles.throughputUnit}>{split.unit}</span>}
          </div>
          <div className={styles.throughputMeta}>
            <span className={styles.throughputMetaItem}>
              <ArrowDownOutlined />
              {t('pages.requests.throughput.totalDown', {
                value: trafficAvailable ? formatBytes(download.total) : '--',
              })}
            </span>
            <span className={styles.throughputMetaItem}>
              <ArrowUpOutlined />
              {trafficAvailable ? formatRate(upload.rate) : '--'}
            </span>
          </div>
          <div className={styles.sparklineWrap}>
            <Sparkline data={download.history} color={token.colorPrimary} />
          </div>
        </section>

        <section className={cx(styles.card, styles.distributionCard)}>
          <div className={styles.cardHeader}>
            <span className={styles.cardTitle}>
              <ApartmentOutlined className={styles.titleIcon} />
              {t('pages.requests.distribution.title')}
            </span>
            <span className={styles.headerHint}>
              {t('pages.requests.distribution.recent', { count: requests.length })}
            </span>
          </div>
          <div className={styles.bar}>
            {requests.length > 0 &&
              ROUTE_ORDER.map((route) => {
                const count = counts[route];
                if (count === 0) {
                  return null;
                }
                return (
                  <span
                    key={route}
                    className={styles.barSegment}
                    style={{
                      width: `${(count / requests.length) * 100}%`,
                      backgroundColor: routeColors[route],
                    }}
                  />
                );
              })}
          </div>
          <div className={styles.legend}>
            {ROUTE_ORDER.map((route) => (
              <span key={route} className={styles.legendItem}>
                <span
                  className={styles.legendDot}
                  style={{ backgroundColor: routeColors[route] }}
                />
                {t(ROUTE_MESSAGE_KEYS[route])}
                <span className={styles.legendCount}>{counts[route]}</span>
              </span>
            ))}
          </div>
          <div className={styles.qualityGrid}>
            <div className={styles.qualityTile}>
              <span className={styles.qualityLabel}>
                {t('pages.requests.distribution.httpAvg')}
              </span>
              <span className={styles.qualityValue}>{formatLatency(httpAvgMs)}</span>
              <span className={styles.qualitySub}>
                {t('pages.requests.distribution.success', {
                  value: formatPercent(httpSuccessRate),
                })}
              </span>
            </div>
            <div className={styles.qualityTile}>
              <span className={styles.qualityLabel}>
                {t('pages.requests.distribution.dnsAvg')}
              </span>
              <span className={styles.qualityValue}>{formatLatency(dnsAvg)}</span>
              <span className={styles.qualitySub}>
                {t('pages.requests.distribution.success', {
                  value: formatPercent(dnsSuccessRate),
                })}
              </span>
            </div>
          </div>
        </section>
      </div>

      <section className={styles.card}>
        <div className={styles.cardHeader}>
          <span className={styles.cardTitle}>
            <ClusterOutlined className={styles.titleIcon} />
            {t('pages.requests.hosts.title')}
          </span>
          <div className={styles.sortToggle}>
            <button
              type="button"
              className={cx(
                styles.sortToggleButton,
                hostSort === 'connections' && styles.sortToggleActive,
              )}
              onClick={() => onHostSortChange('connections')}
            >
              {t('pages.requests.hosts.byConnections')}
            </button>
            <button
              type="button"
              className={cx(
                styles.sortToggleButton,
                hostSort === 'traffic' && styles.sortToggleActive,
              )}
              onClick={() => onHostSortChange('traffic')}
            >
              {t('pages.requests.hosts.byTraffic')}
            </button>
          </div>
        </div>
        <Table<HostSummary>
          rowKey="host"
          size="small"
          pagination={false}
          columns={columns}
          dataSource={hosts}
          locale={{
            emptyText: (
              <Empty
                image={Empty.PRESENTED_IMAGE_SIMPLE}
                description={t('pages.requests.hosts.empty')}
              />
            ),
          }}
        />
      </section>
    </div>
  );
}
