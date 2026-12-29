import { Reveal } from '@/components';
import { useTranslation } from '@/locales';
import { copyText } from '@/utils';
import {
  ClearOutlined,
  DashboardOutlined,
  MoreOutlined,
  ReloadOutlined,
  SearchOutlined,
} from '@ant-design/icons';
import { App, Button, Dropdown, Input } from 'antd';
import type { MenuProps } from 'antd';
import { useCallback, useMemo, useState } from 'react';
import type { ReactElement } from 'react';

import { ConnectionDetail } from './components/connection-detail';
import { DnsDetail } from './components/dns-detail';
import { OverviewPanel } from './components/overview-panel';
import { RequestList } from './components/request-list';
import { useRequestsData } from './hooks/use-requests-data';
import {
  groupByMinute,
  requestRoute,
  type ConnectionFilter,
  type ConnectionSort,
  type DnsFilter,
  type DnsRecord,
  type HostSort,
  type RequestRecord,
  type RequestsTab,
} from './model';
import useStyles from './style';

const EMPTY_REQUESTS: RequestRecord[] = [];
const EMPTY_DNS_RECORDS: DnsRecord[] = [];

export default function RequestsPage(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { message } = App.useApp();
  const { snapshot, metrics, connected, upload, download, refresh } = useRequestsData();

  const [tab, setTab] = useState<RequestsTab>('connections');
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [searchOpen, setSearchOpen] = useState(false);
  const [searchText, setSearchText] = useState('');
  const [connectionFilter, setConnectionFilter] = useState<ConnectionFilter>('all');
  const [connectionSort, setConnectionSort] = useState<ConnectionSort>('time');
  const [dnsFilter, setDnsFilter] = useState<DnsFilter>('all');
  const [hostSort, setHostSort] = useState<HostSort>('connections');
  const [onlyHost, setOnlyHost] = useState<string | null>(null);
  const [hiddenHosts, setHiddenHosts] = useState<string[]>([]);

  const rawRequests = snapshot?.recent_requests ?? EMPTY_REQUESTS;
  const rawDns = snapshot?.recent_dns_queries ?? EMPTY_DNS_RECORDS;
  const newestRequests = useMemo(() => [...rawRequests].reverse(), [rawRequests]);
  const newestDns = useMemo(() => [...rawDns].reverse(), [rawDns]);
  const query = searchText.trim().toLowerCase();

  const connectionGroups = useMemo(() => {
    const filtered = newestRequests.filter((record) => {
      if (hiddenHosts.includes(record.host)) {
        return false;
      }
      if (onlyHost && record.host !== onlyHost) {
        return false;
      }
      const failed = record.error !== null || record.status === null;
      if (connectionFilter === 'failed' && !failed) {
        return false;
      }
      if (connectionFilter === 'ok' && failed) {
        return false;
      }
      if (connectionFilter === 'cached' && requestRoute(record) !== 'cache') {
        return false;
      }
      if (query) {
        const haystack = `${record.host} ${record.url} ${record.method}`.toLowerCase();
        if (!haystack.includes(query)) {
          return false;
        }
      }
      return true;
    });
    const groups = groupByMinute(filtered, (record) => record.timestamp_ms);
    if (connectionSort === 'time') {
      return groups;
    }
    return groups.map((group) => ({
      ...group,
      items: [...group.items].sort((left, right) =>
        connectionSort === 'duration'
          ? right.elapsed_ms - left.elapsed_ms
          : right.bytes_received - left.bytes_received,
      ),
    }));
  }, [connectionFilter, connectionSort, hiddenHosts, newestRequests, onlyHost, query]);

  const dnsGroups = useMemo(() => {
    const filtered = newestDns.filter((record) => {
      if (hiddenHosts.includes(record.host)) {
        return false;
      }
      if (onlyHost && record.host !== onlyHost) {
        return false;
      }
      if (dnsFilter === 'ok' && !record.ok) {
        return false;
      }
      if (dnsFilter === 'failed' && record.ok) {
        return false;
      }
      if (query) {
        const haystack = `${record.host} ${record.addresses.join(' ')} ${record.error ?? ''}`.toLowerCase();
        if (!haystack.includes(query)) {
          return false;
        }
      }
      return true;
    });
    return groupByMinute(filtered, (record) => record.timestamp_ms);
  }, [dnsFilter, hiddenHosts, newestDns, onlyHost, query]);

  const connectionCounts = useMemo(() => {
    const failed = newestRequests.filter(
      (record) => record.error !== null || record.status === null,
    ).length;
    const cached = newestRequests.filter((record) => requestRoute(record) === 'cache').length;
    return {
      all: snapshot?.requests_total ?? 0,
      ok: newestRequests.length - failed,
      failed,
      cached,
    };
  }, [newestRequests, snapshot?.requests_total]);

  const dnsCounts = useMemo(() => {
    const ok = newestDns.filter((record) => record.ok).length;
    return { all: snapshot?.dns_queries_total ?? 0, ok, failed: newestDns.length - ok };
  }, [newestDns, snapshot?.dns_queries_total]);

  const selectedRequest = selectedKey?.startsWith('request-')
    ? (newestRequests.find((record) => `request-${record.id}` === selectedKey) ?? null)
    : null;
  const selectedDns = selectedKey?.startsWith('dns-')
    ? (newestDns.find((record) => `dns-${record.id}` === selectedKey) ?? null)
    : null;
  const relatedRequests = useMemo(
    () => (selectedDns ? newestRequests.filter((record) => record.host === selectedDns.host) : []),
    [newestRequests, selectedDns],
  );

  const handleTabChange = (next: RequestsTab) => {
    setTab(next);
    setSelectedKey(null);
    setOnlyHost(null);
  };

  const handleCopy = useCallback(
    async (text: string) => {
      try {
        await copyText(text);
        message.success(t('pages.requests.detail.copied'));
      } catch {
        message.error(t('pages.requests.detail.copyFailed'));
      }
    },
    [message, t],
  );

  const handleOnlyHost = (host: string) => {
    setOnlyHost(host);
    setHiddenHosts((current) => current.filter((item) => item !== host));
  };

  const handleHideHost = (host: string) => {
    setHiddenHosts((current) => (current.includes(host) ? current : [...current, host]));
    if (onlyHost === host) {
      setOnlyHost(null);
    }
    setSelectedKey(null);
  };

  const handleReset = () => {
    setSearchText('');
    setOnlyHost(null);
    setHiddenHosts([]);
    setConnectionFilter('all');
    setDnsFilter('all');
    setConnectionSort('time');
    setSelectedKey(null);
  };

  const handleSearchToggle = () => {
    if (searchOpen) {
      setSearchText('');
    }
    setSearchOpen(!searchOpen);
  };

  const handleSelectRelated = (record: RequestRecord) => {
    setTab('connections');
    setOnlyHost(null);
    setSelectedKey(`request-${record.id}`);
  };

  const moreItems: MenuProps['items'] = [
    { key: 'refresh', icon: <ReloadOutlined />, label: t('pages.requests.more.refresh') },
    {
      key: 'overview',
      icon: <DashboardOutlined />,
      label: t('pages.requests.more.clearSelection'),
      disabled: selectedKey === null,
    },
    { type: 'divider' },
    { key: 'reset', icon: <ClearOutlined />, label: t('pages.requests.more.reset') },
  ];

  const handleMore: MenuProps['onClick'] = ({ key }) => {
    if (key === 'refresh') {
      refresh();
    } else if (key === 'overview') {
      setSelectedKey(null);
    } else if (key === 'reset') {
      handleReset();
    }
  };

  return (
    <div className={styles.page}>
      <div className={styles.header}>
        <div className={styles.headerLeft}>
          <h1 className={styles.pageTitle}>{t('pages.requests.title')}</h1>
          {searchOpen && (
            <Input
              allowClear
              autoFocus
              className={styles.searchInput}
              prefix={<SearchOutlined />}
              placeholder={t('pages.requests.search.placeholder')}
              value={searchText}
              onChange={(event) => setSearchText(event.target.value)}
            />
          )}
        </div>
        <div className={styles.headerActions}>
          <Button
            className={styles.headerButton}
            shape="circle"
            icon={<SearchOutlined />}
            aria-label={t('pages.requests.search.open')}
            onClick={handleSearchToggle}
          />
          <Dropdown
            trigger={['click']}
            placement="bottomRight"
            menu={{ items: moreItems, onClick: handleMore }}
          >
            <Button
              className={styles.headerButton}
              shape="circle"
              icon={<MoreOutlined />}
              aria-label={t('pages.requests.more.label')}
            />
          </Dropdown>
        </div>
      </div>

      <div className={styles.layout}>
        <aside className={styles.leftPane}>
          <RequestList
            tab={tab}
            onTabChange={handleTabChange}
            connectionGroups={connectionGroups}
            dnsGroups={dnsGroups}
            connectionCounts={connectionCounts}
            dnsCounts={dnsCounts}
            connectionFilter={connectionFilter}
            onConnectionFilterChange={setConnectionFilter}
            connectionSort={connectionSort}
            onConnectionSortChange={setConnectionSort}
            dnsFilter={dnsFilter}
            onDnsFilterChange={setDnsFilter}
            selectedKey={selectedKey}
            onSelect={setSelectedKey}
            onRefresh={refresh}
            onlyHost={onlyHost}
            onClearOnlyHost={() => setOnlyHost(null)}
            hiddenCount={hiddenHosts.length}
            onShowAllHosts={() => setHiddenHosts([])}
            onCopy={(text) => void handleCopy(text)}
            onOnlyHost={handleOnlyHost}
            onHideHost={handleHideHost}
          />
        </aside>

        <div className={styles.rightPane}>
          <Reveal
            key={
              selectedRequest
                ? `request-${selectedRequest.id}`
                : selectedDns
                  ? `dns-${selectedDns.id}`
                  : `overview-${tab}`
            }
            duration={0.32}
            y={8}
          >
            {selectedRequest ? (
              <ConnectionDetail
                record={selectedRequest}
                onCopy={(text) => void handleCopy(text)}
                onOnlyHost={handleOnlyHost}
                onHideHost={handleHideHost}
              />
            ) : selectedDns ? (
              <DnsDetail
                record={selectedDns}
                relatedRequests={relatedRequests}
                onSelectRelated={handleSelectRelated}
                onCopy={(text) => void handleCopy(text)}
                onOnlyHost={handleOnlyHost}
                onHideHost={handleHideHost}
              />
            ) : (
              <OverviewPanel
                snapshot={snapshot}
                metrics={metrics}
                connected={connected}
                upload={upload}
                download={download}
                requests={newestRequests}
                dnsRecords={newestDns}
                hostSort={hostSort}
                onHostSortChange={setHostSort}
              />
            )}
          </Reveal>
        </div>
      </div>
    </div>
  );
}
