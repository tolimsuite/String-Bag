import { ContextMenu, EmptyState, PillTabs, SurfaceCard } from '@/components';
import type { PillTabOption } from '@/components';
import { useTranslation } from '@/locales';
import { copyText, formatBytes } from '@/utils';
import { ClusterOutlined, CopyOutlined } from '@ant-design/icons';
import { App, theme } from 'antd';
import { useCallback, useMemo, useState } from 'react';
import type { ReactElement } from 'react';

import {
  aggregateHosts,
  formatPercent,
  sortHosts,
  trafficShare,
  type HostSort,
  type RequestRecord,
} from '../model';
import useStyles from '../style';

const TOP_HOSTS = 8;

interface HostRankingProps {
  records: RequestRecord[];
  className?: string;
}

export function HostRanking({ records, className }: HostRankingProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { message } = App.useApp();
  const { token } = theme.useToken();
  const [sort, setSort] = useState<HostSort>('traffic');

  const hosts = useMemo(() => sortHosts(aggregateHosts(records), sort), [records, sort]);
  const totalTraffic = useMemo(
    () => hosts.reduce((sum, host) => sum + host.total, 0),
    [hosts],
  );
  const visibleHosts = hosts.slice(0, TOP_HOSTS);
  const allHostsText = hosts.map((host) => host.host).join('\n');

  const badgePalette = useMemo(
    () => [
      token.colorPrimaryBg,
      token.colorSuccessBg,
      token.colorWarningBg,
      token.colorInfoBg,
      token.colorFillSecondary,
    ],
    [token],
  );

  const sortOptions: PillTabOption<HostSort>[] = [
    { key: 'traffic', label: t('pages.traffic.hosts.sort.traffic') },
    { key: 'requests', label: t('pages.traffic.hosts.sort.requests') },
    { key: 'download', label: t('pages.traffic.hosts.sort.download') },
  ];

  const copy = useCallback(
    async (text: string, successKey: 'pages.traffic.hosts.hostCopied' | 'pages.traffic.hosts.allCopied') => {
      try {
        await copyText(text);
        message.success(t(successKey));
      } catch {
        message.error(t('pages.traffic.hosts.copyFailed'));
      }
    },
    [message, t],
  );

  return (
    <SurfaceCard className={cx(styles.fillCard, className)}>
      <div className={styles.cardHeader}>
        <div className={styles.cardTitleGroup}>
          <span className={styles.cardTitle}>
            <ClusterOutlined className={styles.titleIcon} />
            {t('pages.traffic.hosts.title')}
          </span>
          <span className={styles.cardHint}>
            {t('pages.traffic.hosts.recent', { count: records.length })}
          </span>
        </div>
        <PillTabs
          size="small"
          options={sortOptions}
          value={sort}
          onChange={setSort}
          ariaLabel={t('pages.traffic.hosts.sortLabel')}
        />
      </div>

      {hosts.length === 0 ? (
        <EmptyState description={t('pages.traffic.hosts.empty')}>
          <span className={styles.emptyHint}>{t('pages.traffic.hosts.emptyHint')}</span>
        </EmptyState>
      ) : (
        <div className={styles.hostList}>
          {visibleHosts.map((item, index) => {
            const share = trafficShare(item.total, totalTraffic);
            const shareText = formatPercent(share);
            return (
              <ContextMenu
                key={item.host}
                items={[
                  {
                    key: 'copyHost',
                    icon: <CopyOutlined />,
                    label: t('pages.traffic.hosts.copyHost'),
                  },
                  {
                    key: 'copyAllHosts',
                    icon: <CopyOutlined />,
                    label: t('pages.traffic.hosts.copyAllHosts'),
                  },
                ]}
                onClick={({ key, domEvent }) => {
                  domEvent.stopPropagation();
                  if (key === 'copyHost') {
                    void copy(item.host, 'pages.traffic.hosts.hostCopied');
                  } else if (key === 'copyAllHosts') {
                    void copy(allHostsText, 'pages.traffic.hosts.allCopied');
                  }
                }}
              >
                <div className={styles.hostRow} title={item.host}>
                  <div className={styles.hostRowMain}>
                    <span
                      className={styles.hostBadge}
                      style={{
                        backgroundColor: badgePalette[index % badgePalette.length],
                      }}
                    >
                      {item.host.slice(0, 1).toUpperCase()}
                    </span>
                    <div className={styles.hostInfo}>
                      <span className={styles.hostName}>{item.host}</span>
                      <span className={styles.hostMeta}>
                        {t('pages.traffic.hosts.requestCount', {
                          count: item.requests.toLocaleString(),
                        })}
                        {' · '}
                        {t('pages.traffic.hosts.download')} {formatBytes(item.download)}
                        {' · '}
                        {t('pages.traffic.hosts.upload')} {formatBytes(item.upload)}
                      </span>
                    </div>
                    <div className={styles.hostValues}>
                      <span className={styles.hostTotal}>{formatBytes(item.total)}</span>
                      <span className={styles.hostShare}>{shareText}</span>
                    </div>
                  </div>
                  <div
                    className={styles.hostBarTrack}
                    role="progressbar"
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-valuenow={Math.round(share)}
                    aria-label={t('pages.traffic.hosts.shareLabel', { value: shareText })}
                  >
                    <span
                      className={styles.hostBarFill}
                      style={{
                        width: `${share}%`,
                        minWidth: share > 0 ? 3 : 0,
                      }}
                    />
                  </div>
                </div>
              </ContextMenu>
            );
          })}
        </div>
      )}
    </SurfaceCard>
  );
}
