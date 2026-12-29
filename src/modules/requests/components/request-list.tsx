import { useTranslation } from '@/locales';
import { formatBytes, formatLatency } from '@/utils';
import { ContextMenu } from '@/components';
import {
  CopyOutlined,
  EyeInvisibleOutlined,
  ReloadOutlined,
  SearchOutlined,
  SwapOutlined,
} from '@ant-design/icons';
import { Button, Dropdown, Empty } from 'antd';
import type { MenuProps } from 'antd';
import type { ReactElement } from 'react';

import {
  ROUTE_MESSAGE_KEYS,
  dnsRecordType,
  requestRoute,
  type ConnectionFilter,
  type ConnectionSort,
  type DnsFilter,
  type DnsRecord,
  type RequestRecord,
  type RequestsTab,
  type TimeGroup,
} from '../model';
import { MethodIcon } from './method-icon';
import useStyles from '../style';

export interface ConnectionCounts {
  all: number;
  ok: number;
  failed: number;
  cached: number;
}

export interface DnsCounts {
  all: number;
  ok: number;
  failed: number;
}

interface RequestListProps {
  tab: RequestsTab;
  onTabChange: (tab: RequestsTab) => void;
  connectionGroups: TimeGroup<RequestRecord>[];
  dnsGroups: TimeGroup<DnsRecord>[];
  connectionCounts: ConnectionCounts;
  dnsCounts: DnsCounts;
  connectionFilter: ConnectionFilter;
  onConnectionFilterChange: (filter: ConnectionFilter) => void;
  connectionSort: ConnectionSort;
  onConnectionSortChange: (sort: ConnectionSort) => void;
  dnsFilter: DnsFilter;
  onDnsFilterChange: (filter: DnsFilter) => void;
  selectedKey: string | null;
  onSelect: (key: string) => void;
  onRefresh: () => void;
  onlyHost: string | null;
  onClearOnlyHost: () => void;
  hiddenCount: number;
  onShowAllHosts: () => void;
  onCopy: (text: string) => void;
  onOnlyHost: (host: string) => void;
  onHideHost: (host: string) => void;
}

function toMenuItems(options: { key: string; label: string; count?: number }[]): MenuProps['items'] {
  return options.map((option) => ({
    key: option.key,
    label:
      option.count === undefined
        ? option.label
        : `${option.label} ${option.count.toLocaleString()}`,
  }));
}

export function RequestList({
  tab,
  onTabChange,
  connectionGroups,
  dnsGroups,
  connectionCounts,
  dnsCounts,
  connectionFilter,
  onConnectionFilterChange,
  connectionSort,
  onConnectionSortChange,
  dnsFilter,
  onDnsFilterChange,
  selectedKey,
  onSelect,
  onRefresh,
  onlyHost,
  onClearOnlyHost,
  hiddenCount,
  onShowAllHosts,
  onCopy,
  onOnlyHost,
  onHideHost,
}: RequestListProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();

  const connectionFilterOptions: { key: ConnectionFilter; label: string; count: number }[] = [
    { key: 'all', label: t('pages.requests.filter.all'), count: connectionCounts.all },
    { key: 'ok', label: t('pages.requests.filter.ok'), count: connectionCounts.ok },
    { key: 'failed', label: t('pages.requests.filter.failed'), count: connectionCounts.failed },
    { key: 'cached', label: t('pages.requests.filter.cached'), count: connectionCounts.cached },
  ];
  const sortOptions: { key: ConnectionSort; label: string }[] = [
    { key: 'time', label: t('pages.requests.sort.time') },
    { key: 'duration', label: t('pages.requests.sort.duration') },
    { key: 'traffic', label: t('pages.requests.sort.traffic') },
  ];
  const dnsFilterOptions: { key: DnsFilter; label: string; count: number }[] = [
    { key: 'all', label: t('pages.requests.filter.all'), count: dnsCounts.all },
    { key: 'ok', label: t('pages.requests.filter.ok'), count: dnsCounts.ok },
    { key: 'failed', label: t('pages.requests.filter.failed'), count: dnsCounts.failed },
  ];

  const activeConnectionFilter =
    connectionFilterOptions.find((option) => option.key === connectionFilter) ??
    connectionFilterOptions[0];
  const activeSort = sortOptions.find((option) => option.key === connectionSort) ?? sortOptions[0];
  const activeDnsFilter =
    dnsFilterOptions.find((option) => option.key === dnsFilter) ?? dnsFilterOptions[0];

  const renderConnectionRow = (record: RequestRecord): ReactElement => {
    const route = requestRoute(record);
    const failed = route === 'error';
    const selected = selectedKey === `request-${record.id}`;
    const host = record.host || record.url;
    const contextItems: MenuProps['items'] = [
      { key: 'copyUrl', icon: <CopyOutlined />, label: t('pages.requests.detail.copyUrl') },
      { key: 'copyHost', icon: <CopyOutlined />, label: t('pages.requests.detail.copyHost') },
      { type: 'divider' },
      { key: 'onlyHost', icon: <SearchOutlined />, label: t('pages.requests.detail.onlyHost') },
      { key: 'hideHost', icon: <EyeInvisibleOutlined />, label: t('pages.requests.detail.hide') },
    ];
    const handleContext: MenuProps['onClick'] = ({ key }) => {
      if (key === 'copyUrl') {
        onCopy(record.url);
      } else if (key === 'copyHost') {
        onCopy(host);
      } else if (key === 'onlyHost') {
        onOnlyHost(host);
      } else if (key === 'hideHost') {
        onHideHost(host);
      }
    };
    return (
      <ContextMenu key={record.id} items={contextItems} onClick={handleContext}>
        <button
          type="button"
          className={cx(styles.row, selected && styles.rowSelected)}
          onClick={() => onSelect(`request-${record.id}`)}
        >
          <span className={cx(styles.rowIcon, failed && styles.rowIconError)}>
            <MethodIcon method={record.method} />
            <span className={cx(styles.rowDot, failed ? styles.rowDotError : styles.rowDotOk)} />
          </span>
          <span className={styles.rowMain}>
            <span className={styles.rowTitle} title={record.url}>
              {record.host || record.url}
            </span>
            <span className={styles.rowMeta}>
              <span className={styles.metaPill}>{record.method}</span>
              <span className={cx(styles.metaPill, failed && styles.metaPillError)}>
                {t(ROUTE_MESSAGE_KEYS[route])}
              </span>
              <span className={styles.metaPill}>{formatLatency(record.elapsed_ms)}</span>
            </span>
          </span>
          <span className={styles.rowRight}>
            <span className={cx(styles.rowPrimary, failed && styles.rowPrimaryError)}>
              {failed ? t('pages.requests.route.error') : (record.status ?? '—')}
            </span>
            <span className={styles.rowSecondary}>{formatBytes(record.bytes_received)}</span>
          </span>
        </button>
      </ContextMenu>
    );
  };

  const renderDnsRow = (record: DnsRecord): ReactElement => {
    const selected = selectedKey === `dns-${record.id}`;
    const type = dnsRecordType(record);
    const contextItems: MenuProps['items'] = [
      { key: 'copyHost', icon: <CopyOutlined />, label: t('pages.requests.detail.copyHost') },
      { key: 'onlyHost', icon: <SearchOutlined />, label: t('pages.requests.detail.onlyHost') },
      { key: 'hideHost', icon: <EyeInvisibleOutlined />, label: t('pages.requests.detail.hide') },
    ];
    const handleContext: MenuProps['onClick'] = ({ key }) => {
      if (key === 'copyHost') {
        onCopy(record.host);
      } else if (key === 'onlyHost') {
        onOnlyHost(record.host);
      } else if (key === 'hideHost') {
        onHideHost(record.host);
      }
    };
    return (
      <ContextMenu key={record.id} items={contextItems} onClick={handleContext}>
        <button
          type="button"
          className={cx(styles.row, selected && styles.rowSelected)}
          onClick={() => onSelect(`dns-${record.id}`)}
        >
          <span className={styles.dnsBadge}>{type}</span>
          <span className={styles.rowMain}>
            <span className={styles.rowTitle} title={record.host}>
              {record.host}
            </span>
            <span className={styles.rowMeta}>
              {record.ok ? (
                <span className={styles.dnsAddress} title={record.addresses.join(', ')}>
                  {record.addresses.join(', ') || '—'}
                </span>
              ) : (
                <span
                  className={cx(styles.dnsAddress, styles.routeError)}
                  title={record.error ?? undefined}
                >
                  {record.error ?? t('pages.requests.dns.failed')}
                </span>
              )}
              <span className={cx(styles.metaPill, !record.ok && styles.metaPillError)}>
                {record.ok ? t('pages.requests.dns.ok') : t('pages.requests.dns.failed')}
              </span>
            </span>
          </span>
          <span className={styles.rowRight}>
            <span className={styles.rowPrimary}>{formatLatency(record.elapsed_ms)}</span>
          </span>
        </button>
      </ContextMenu>
    );
  };

  const renderGroups = <T,>(
    groups: TimeGroup<T>[],
    renderRow: (record: T) => ReactElement,
    emptyText: string,
  ): ReactElement =>
    groups.length === 0 ? (
      <div className={styles.emptyWrap}>
        <Empty image={Empty.PRESENTED_IMAGE_SIMPLE} description={emptyText} />
      </div>
    ) : (
      <>
        {groups.map((group) => (
          <div key={group.key} className={styles.group}>
            <div className={styles.groupHeader}>
              <span>{group.time}</span>
              <span>{group.items.length}</span>
            </div>
            <div className={styles.groupCard}>{group.items.map(renderRow)}</div>
          </div>
        ))}
      </>
    );

  return (
    <div className={styles.leftPaneInner}>
      <div className={styles.tabs} role="tablist" aria-label={t('pages.requests.title')}>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'connections'}
          className={cx(styles.tab, tab === 'connections' && styles.tabActive)}
          onClick={() => onTabChange('connections')}
        >
          {t('pages.requests.tab.connections')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'dns'}
          className={cx(styles.tab, tab === 'dns' && styles.tabActive)}
          onClick={() => onTabChange('dns')}
        >
          {t('pages.requests.tab.dns')}
        </button>
      </div>

      <div className={styles.filterRow}>
        <Dropdown
          trigger={['click']}
          menu={{
            items: toMenuItems(
              tab === 'connections' ? connectionFilterOptions : dnsFilterOptions,
            ),
            selectable: true,
            selectedKeys: [tab === 'connections' ? connectionFilter : dnsFilter],
            onClick: ({ key }) => {
              if (tab === 'connections') {
                onConnectionFilterChange(key as ConnectionFilter);
              } else {
                onDnsFilterChange(key as DnsFilter);
              }
            },
          }}
        >
          <button type="button" className={styles.pillButton}>
            <span className={styles.pillLabel}>
              {tab === 'connections' ? activeConnectionFilter.label : activeDnsFilter.label}
            </span>
            <span className={styles.pillCount}>
              {(tab === 'connections'
                ? activeConnectionFilter.count
                : activeDnsFilter.count
              ).toLocaleString()}
            </span>
            <SwapOutlined className={styles.pillChevron} />
          </button>
        </Dropdown>

        {tab === 'connections' && (
          <Dropdown
            trigger={['click']}
            menu={{
              items: toMenuItems(sortOptions),
              selectable: true,
              selectedKeys: [connectionSort],
              onClick: ({ key }) => onConnectionSortChange(key as ConnectionSort),
            }}
          >
            <button type="button" className={styles.pillButton}>
              <span className={styles.pillLabel}>{activeSort.label}</span>
              <SwapOutlined className={styles.pillChevron} />
            </button>
          </Dropdown>
        )}

        <Button
          className={styles.refreshButton}
          shape="circle"
          icon={<ReloadOutlined />}
          aria-label={t('pages.requests.refresh')}
          onClick={onRefresh}
        />
      </div>

      {(onlyHost || hiddenCount > 0) && (
        <div className={styles.filterChips}>
          {onlyHost && (
            <span className={styles.filterChip}>
              {t('pages.requests.onlyHost', { host: onlyHost })}
              <button
                type="button"
                className={styles.chipClose}
                aria-label={t('pages.requests.clear')}
                onClick={onClearOnlyHost}
              >
                ×
              </button>
            </span>
          )}
          {hiddenCount > 0 && (
            <button type="button" className={styles.hiddenChip} onClick={onShowAllHosts}>
              {t('pages.requests.hiddenHosts', { count: hiddenCount })} · {t('pages.requests.showAll')}
            </button>
          )}
        </div>
      )}

      <div className={styles.listArea}>
        {tab === 'connections'
          ? renderGroups(
              connectionGroups,
              renderConnectionRow,
              t('pages.requests.empty.connections'),
            )
          : renderGroups(dnsGroups, renderDnsRow, t('pages.requests.empty.dns'))}
      </div>
    </div>
  );
}
