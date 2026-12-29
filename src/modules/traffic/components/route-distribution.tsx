import { EmptyState, SurfaceCard } from '@/components';
import { useTranslation } from '@/locales';
import { ApartmentOutlined } from '@ant-design/icons';
import { theme } from 'antd';
import { useMemo } from 'react';
import type { ReactElement } from 'react';

import {
  ROUTE_MESSAGE_KEYS,
  ROUTE_ORDER,
  dnsSuccessRate,
  formatPercent,
  routeCounts,
  type DnsRecord,
  type RequestRecord,
  type RequestRoute,
} from '../model';
import useStyles from '../style';

interface RouteDistributionProps {
  records: RequestRecord[];
  dnsRecords: DnsRecord[];
  connected: boolean;
  loading: boolean;
  className?: string;
}

export function RouteDistribution({
  records,
  dnsRecords,
  connected,
  loading,
  className,
}: RouteDistributionProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { token } = theme.useToken();

  const routeColors = useMemo<Record<RequestRoute, string>>(
    () => ({
      new: token.colorPrimary,
      reused: token.colorPrimaryBorder,
      cache: token.colorSuccess,
      coalesced: token.colorWarning,
      error: token.colorError,
    }),
    [token],
  );

  const counts = useMemo(() => routeCounts(records), [records]);
  const total = records.length;
  const failed = counts.error;
  const succeeded = total - failed;
  const dnsRate = dnsSuccessRate(dnsRecords);
  const dnsTotal = dnsRecords.length;

  return (
    <SurfaceCard className={cx(styles.fillCard, className)}>
      <div className={styles.cardHeader}>
        <div className={styles.cardTitleGroup}>
          <span className={styles.cardTitle}>
            <ApartmentOutlined className={styles.titleIcon} />
            {t('pages.traffic.routes.title')}
          </span>
          <span className={styles.cardHint}>
            {t('pages.traffic.routes.recent', { count: total })}
          </span>
        </div>
      </div>

      {total === 0 ? (
        <EmptyState
          description={
            !connected && !loading
              ? t('pages.traffic.routes.offline')
              : t('pages.traffic.routes.empty')
          }
        />
      ) : (
        <>
          <div className={styles.routeBar}>
            {ROUTE_ORDER.map((route) => {
              const count = counts[route];
              if (count === 0) {
                return null;
              }
              const share = (count / total) * 100;
              return (
                <span
                  key={route}
                  className={styles.routeSegment}
                  style={{
                    width: `${share}%`,
                    minWidth: 4,
                    backgroundColor: routeColors[route],
                  }}
                  title={`${t(ROUTE_MESSAGE_KEYS[route])} ${count.toLocaleString()} (${formatPercent(share)})`}
                />
              );
            })}
          </div>

          <div className={styles.routeLegend}>
            {ROUTE_ORDER.map((route) => (
              <span key={route} className={styles.routeLegendItem}>
                <span
                  className={styles.routeLegendDot}
                  style={{ backgroundColor: routeColors[route] }}
                />
                <span className={styles.routeLegendLabel}>{t(ROUTE_MESSAGE_KEYS[route])}</span>
                <span className={styles.routeLegendCount}>{counts[route].toLocaleString()}</span>
              </span>
            ))}
          </div>

          <div className={styles.routeStats}>
            <div className={styles.routeStat}>
              <span className={styles.routeStatLabel}>{t('pages.traffic.routes.success')}</span>
              <span className={styles.routeStatValue}>{succeeded.toLocaleString()}</span>
              <span className={styles.routeStatSub}>
                {t('pages.traffic.routes.share', {
                  value: formatPercent((succeeded / total) * 100),
                })}
              </span>
            </div>
            <div className={styles.routeStat}>
              <span className={styles.routeStatLabel}>{t('pages.traffic.routes.failed')}</span>
              <span
                className={cx(styles.routeStatValue, failed > 0 && styles.routeStatDanger)}
              >
                {failed.toLocaleString()}
              </span>
              <span className={styles.routeStatSub}>
                {t('pages.traffic.routes.share', {
                  value: formatPercent((failed / total) * 100),
                })}
              </span>
            </div>
            <div className={styles.routeStat}>
              <span className={styles.routeStatLabel}>
                {t('pages.traffic.routes.dnsSuccess')}
              </span>
              <span className={styles.routeStatValue}>{formatPercent(dnsRate)}</span>
              <span className={styles.routeStatSub}>
                {t('pages.traffic.routes.dnsTotal', { count: dnsTotal.toLocaleString() })}
              </span>
            </div>
          </div>
        </>
      )}
    </SurfaceCard>
  );
}
