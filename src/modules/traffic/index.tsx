import { PageHeader, Reveal } from '@/components';
import { useTranslation } from '@/locales';
import { ReloadOutlined } from '@ant-design/icons';
import { Button } from 'antd';
import type { ReactElement } from 'react';

import { EnginePanel } from './components/engine-panel';
import { FlowStatTiles } from './components/flow-stat-tiles';
import { HostRanking } from './components/host-ranking';
import { RouteDistribution } from './components/route-distribution';
import { TrafficChart } from './components/traffic-chart';
import { useTrafficData } from './hooks/use-traffic-data';
import type { DnsRecord, RequestRecord } from './model';
import useStyles from './style';

const EMPTY_REQUESTS: RequestRecord[] = [];
const EMPTY_DNS_RECORDS: DnsRecord[] = [];

export default function TrafficPage(): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const {
    snapshot,
    metrics,
    adaptive,
    history,
    connected,
    loading,
    refreshing,
    upload,
    download,
    refresh,
  } = useTrafficData();

  const trafficAvailable = snapshot?.traffic != null;
  const trafficLive = connected && trafficAvailable;
  const records = snapshot?.recent_requests ?? EMPTY_REQUESTS;
  const dnsRecords = snapshot?.recent_dns_queries ?? EMPTY_DNS_RECORDS;
  const statusKey = loading
    ? 'pages.traffic.status.loading'
    : connected
      ? 'pages.traffic.status.live'
      : 'pages.traffic.status.offline';

  return (
    <div className={styles.page}>
      <PageHeader
        title={t('pages.traffic.title')}
        actions={
          <Button
            className={styles.refreshButton}
            shape="circle"
            icon={<ReloadOutlined />}
            loading={refreshing}
            aria-label={t('pages.traffic.refresh')}
            title={t('pages.traffic.refresh')}
            onClick={refresh}
          />
        }
      >
        <span className={cx(styles.statusPill, !loading && connected && styles.statusPillLive)}>
          <span
            className={cx(
              styles.statusDot,
              loading ? styles.statusDotLoading : connected && styles.statusDotLive,
            )}
          />
          {t(statusKey)}
        </span>
      </PageHeader>

      <Reveal>
        <FlowStatTiles
          snapshot={snapshot}
          download={download}
          upload={upload}
          trafficLive={trafficLive}
        />
      </Reveal>

      <Reveal delay={0.06}>
        <TrafficChart
          history={history}
          downloadRate={download.rate}
          uploadRate={upload.rate}
          trafficAvailable={trafficLive}
          connected={connected}
          loading={loading}
        />
      </Reveal>

      <div className={styles.gridTwo}>
        <Reveal className={styles.revealCell} delay={0.12}>
          <HostRanking records={records} />
        </Reveal>
        <Reveal className={styles.revealCell} delay={0.16}>
          <RouteDistribution
            records={records}
            dnsRecords={dnsRecords}
            connected={connected}
            loading={loading}
          />
        </Reveal>
      </div>

      <Reveal delay={0.2}>
        <EnginePanel snapshot={snapshot} metrics={metrics} adaptive={adaptive} />
      </Reveal>
    </div>
  );
}
