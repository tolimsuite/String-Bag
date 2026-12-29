import { AnimatedNumber, SurfaceCard, StatTile } from '@/components';
import { useTranslation } from '@/locales';
import { formatBytes, formatRate } from '@/utils';
import type { TrafficSeries } from '@/utils';
import {
  ApiOutlined,
  ArrowDownOutlined,
  ArrowUpOutlined,
  DatabaseOutlined,
  GlobalOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import type { ReactElement, ReactNode } from 'react';

import {
  dnsSuccessRate,
  formatCount,
  formatPercent,
  rateDisplay,
  requestRoute,
  type TrafficSnapshot,
} from '../model';
import useStyles from '../style';

interface FlowStatTilesProps {
  snapshot: TrafficSnapshot | null;
  download: TrafficSeries;
  upload: TrafficSeries;
  trafficLive: boolean;
}

export function FlowStatTiles({
  snapshot,
  download,
  upload,
  trafficLive,
}: FlowStatTilesProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();

  const unavailable =
    snapshot !== null && snapshot.traffic === null
      ? t('pages.traffic.tiles.trafficUnavailable')
      : '—';

  const rateNode = (rate: number): ReactNode => {
    if (!trafficLive) {
      return '—';
    }
    const display = rateDisplay(rate);
    return (
      <>
        <AnimatedNumber value={display.value} decimals={display.decimals} duration={0.4} />
        <span className={styles.statUnit}>{display.unit}</span>
      </>
    );
  };

  const requests = snapshot?.recent_requests ?? [];
  const failedRequests = requests.filter((record) => requestRoute(record) === 'error').length;
  const succeededRequests = requests.length - failedRequests;
  const dnsRate = dnsSuccessRate(snapshot?.recent_dns_queries ?? []);

  return (
    <SurfaceCard className={styles.hoverCard}>
      <div className={styles.tilesGrid}>
        <StatTile
          className={styles.liveTile}
          tone="primary"
          label={
            <>
              <ArrowDownOutlined />
              {t('pages.traffic.tiles.download')}
            </>
          }
          value={rateNode(download.rate)}
          sub={
            trafficLive
              ? t('pages.traffic.tiles.peakSub', { value: formatRate(download.peak) })
              : unavailable
          }
        />
        <StatTile
          className={styles.liveTile}
          label={
            <>
              <ArrowUpOutlined />
              {t('pages.traffic.tiles.upload')}
            </>
          }
          value={rateNode(upload.rate)}
          sub={
            trafficLive
              ? t('pages.traffic.tiles.peakSub', { value: formatRate(upload.peak) })
              : unavailable
          }
        />
        <StatTile
          label={
            <>
              <ThunderboltOutlined />
              {t('pages.traffic.tiles.peakDownload')}
            </>
          }
          value={trafficLive ? formatRate(download.peak) : '—'}
          sub={
            trafficLive
              ? t('pages.traffic.tiles.currentSub', { value: formatRate(download.rate) })
              : '—'
          }
        />
        <StatTile
          label={
            <>
              <ThunderboltOutlined />
              {t('pages.traffic.tiles.peakUpload')}
            </>
          }
          value={trafficLive ? formatRate(upload.peak) : '—'}
          sub={
            trafficLive
              ? t('pages.traffic.tiles.currentSub', { value: formatRate(upload.rate) })
              : '—'
          }
        />
        <StatTile
          label={
            <>
              <DatabaseOutlined />
              {t('pages.traffic.tiles.totalDownload')}
            </>
          }
          value={trafficLive ? formatBytes(download.total) : '—'}
          sub={trafficLive ? t('pages.traffic.tiles.sessionSub') : '—'}
        />
        <StatTile
          label={
            <>
              <DatabaseOutlined />
              {t('pages.traffic.tiles.totalUpload')}
            </>
          }
          value={trafficLive ? formatBytes(upload.total) : '—'}
          sub={trafficLive ? t('pages.traffic.tiles.sessionSub') : '—'}
        />
        <StatTile
          label={
            <>
              <ApiOutlined />
              {t('pages.traffic.tiles.requests')}
            </>
          }
          value={formatCount(snapshot?.requests_total)}
          sub={
            snapshot
              ? t('pages.traffic.tiles.requestsSub', {
                  ok: formatCount(succeededRequests),
                  failed: formatCount(failedRequests),
                })
              : '—'
          }
        />
        <StatTile
          label={
            <>
              <GlobalOutlined />
              {t('pages.traffic.tiles.dns')}
            </>
          }
          value={formatCount(snapshot?.dns_queries_total)}
          sub={
            snapshot
              ? t('pages.traffic.tiles.dnsSub', { value: formatPercent(dnsRate) })
              : '—'
          }
        />
      </div>
    </SurfaceCard>
  );
}
