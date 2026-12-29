import { useTranslation } from '@/locales';
import type { MessageKey } from '@/locales';
import { Empty, Table } from 'antd';
import type { TableProps } from 'antd';
import { useMemo, useState } from 'react';
import type { ReactElement } from 'react';

import {
  formatBytes,
  formatLatency,
  requestRoute,
  type DnsRecord,
  type PoolStats,
  type RequestRecord,
  type RequestRoute,
} from '../model';
import useStyles from '../style';

type ActivityTab = 'connections' | 'requests' | 'dns';

interface ActivityCardProps {
  pool: PoolStats | null;
  requestsTotal: number;
  dnsQueriesTotal: number;
  recentRequests: RequestRecord[];
  recentDnsQueries: DnsRecord[];
}

interface PoolRow {
  key: string;
  label: string;
  value: number;
}

const ROUTE_KEYS: Record<RequestRoute, MessageKey> = {
  error: 'pages.overview.route.error',
  cache: 'pages.overview.route.cache',
  coalesced: 'pages.overview.route.coalesced',
  reused: 'pages.overview.route.reused',
  new: 'pages.overview.route.new',
};

const VISIBLE_ROWS = 5;

export function ActivityCard({
  pool,
  requestsTotal,
  dnsQueriesTotal,
  recentRequests,
  recentDnsQueries,
}: ActivityCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const [activeTab, setActiveTab] = useState<ActivityTab>('connections');

  const requestRows = useMemo(
    () => [...recentRequests].reverse().slice(0, VISIBLE_ROWS),
    [recentRequests],
  );
  const dnsRows = useMemo(
    () => [...recentDnsQueries].reverse().slice(0, VISIBLE_ROWS),
    [recentDnsQueries],
  );
  const poolRows = useMemo<PoolRow[]>(
    () =>
      pool
        ? [
            { key: 'idle', label: t('pages.overview.pool.idle'), value: pool.idle },
            { key: 'idle_hosts', label: t('pages.overview.pool.idleHosts'), value: pool.idle_hosts },
            { key: 'hits', label: t('pages.overview.pool.hits'), value: pool.hits },
            { key: 'created', label: t('pages.overview.pool.created'), value: pool.created },
            { key: 'evicted', label: t('pages.overview.pool.evicted'), value: pool.evicted },
            { key: 'expired', label: t('pages.overview.pool.expired'), value: pool.expired },
          ]
        : [],
    [pool, t],
  );

  const poolColumns = useMemo<TableProps<PoolRow>['columns']>(
    () => [
      { title: t('pages.overview.columns.metric'), dataIndex: 'label', key: 'label' },
      {
        title: t('pages.overview.columns.value'),
        dataIndex: 'value',
        key: 'value',
        align: 'right',
        render: (value: number) => value.toLocaleString(),
      },
    ],
    [t],
  );

  const requestColumns = useMemo<TableProps<RequestRecord>['columns']>(
    () => [
      {
        title: t('pages.overview.columns.source'),
        dataIndex: 'method',
        key: 'method',
        width: 78,
        render: (method: string) => <span className={styles.methodCell}>{method}</span>,
      },
      {
        title: t('pages.overview.columns.target'),
        dataIndex: 'host',
        key: 'host',
        ellipsis: true,
        render: (_: unknown, record: RequestRecord) => (
          <span className={styles.targetCell} title={record.url}>
            {record.host || record.url}
          </span>
        ),
      },
      {
        title: t('pages.overview.columns.route'),
        key: 'route',
        width: 92,
        render: (_: unknown, record: RequestRecord) => {
          const route = requestRoute(record);
          return (
            <span className={cx(styles.routeCell, route === 'error' && styles.routeCellError)}>
              {t(ROUTE_KEYS[route])}
            </span>
          );
        },
      },
      {
        title: t('pages.overview.columns.download'),
        dataIndex: 'bytes_received',
        key: 'bytes_received',
        width: 88,
        align: 'right',
        render: (value: number) => formatBytes(value),
      },
      {
        title: t('pages.overview.columns.upload'),
        dataIndex: 'bytes_sent',
        key: 'bytes_sent',
        width: 88,
        align: 'right',
        render: (value: number) => formatBytes(value),
      },
    ],
    [cx, styles, t],
  );

  const dnsColumns = useMemo<TableProps<DnsRecord>['columns']>(
    () => [
      {
        title: t('pages.overview.columns.target'),
        dataIndex: 'host',
        key: 'host',
        width: 150,
        ellipsis: true,
      },
      {
        title: t('pages.overview.columns.result'),
        key: 'result',
        ellipsis: true,
        render: (_: unknown, record: DnsRecord) =>
          record.ok ? (
            <span title={record.addresses.join(', ')}>
              {record.addresses.join(', ') || '--'}
            </span>
          ) : (
            <span className={styles.routeCellError} title={record.error ?? undefined}>
              {record.error ?? '--'}
            </span>
          ),
      },
      {
        title: t('pages.overview.columns.latency'),
        dataIndex: 'elapsed_ms',
        key: 'elapsed_ms',
        width: 82,
        align: 'right',
        render: (value: number) => formatLatency(value),
      },
    ],
    [styles, t],
  );

  const emptyText = (
    <Empty
      image={Empty.PRESENTED_IMAGE_SIMPLE}
      description={t('pages.overview.activity.empty')}
    />
  );

  const chips: { key: ActivityTab; count: number; label: string }[] = [
    {
      key: 'connections',
      count: pool?.idle ?? 0,
      label: t('pages.overview.activity.connections'),
    },
    {
      key: 'requests',
      count: requestsTotal,
      label: t('pages.overview.activity.requests'),
    },
    {
      key: 'dns',
      count: dnsQueriesTotal,
      label: t('pages.overview.activity.dns'),
    },
  ];

  return (
    <section className={cx(styles.card, styles.activityCard)}>
      <div className={styles.chips} role="tablist" aria-label={t('pages.overview.activity.title')}>
        {chips.map((chip) => (
          <button
            key={chip.key}
            type="button"
            role="tab"
            aria-selected={activeTab === chip.key}
            className={cx(styles.chip, activeTab === chip.key && styles.chipActive)}
            onClick={() => setActiveTab(chip.key)}
          >
            <span className={styles.chipCount}>{chip.count.toLocaleString()}</span>
            {chip.label}
          </button>
        ))}
      </div>

      <div className={styles.tableWrap}>
        {activeTab === 'connections' && (
          <Table<PoolRow>
            rowKey="key"
            size="small"
            pagination={false}
            columns={poolColumns}
            dataSource={poolRows}
            locale={{ emptyText }}
          />
        )}
        {activeTab === 'requests' && (
          <Table<RequestRecord>
            rowKey="id"
            size="small"
            pagination={false}
            columns={requestColumns}
            dataSource={requestRows}
            locale={{ emptyText }}
          />
        )}
        {activeTab === 'dns' && (
          <Table<DnsRecord>
            rowKey="id"
            size="small"
            pagination={false}
            columns={dnsColumns}
            dataSource={dnsRows}
            locale={{ emptyText }}
          />
        )}
      </div>
    </section>
  );
}
