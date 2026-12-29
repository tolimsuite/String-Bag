import { useTranslation } from '@/locales';
import { formatBytes, formatClockTime, formatLatency, formatRate } from '@/utils';
import {
  ArrowDownOutlined,
  ArrowUpOutlined,
  CopyOutlined,
  EyeInvisibleOutlined,
  MoreOutlined,
  SearchOutlined,
  StopOutlined,
} from '@ant-design/icons';
import { Button, Dropdown, Tooltip } from 'antd';
import type { MenuProps } from 'antd';
import { useState } from 'react';
import type { ReactElement } from 'react';

import {
  ROUTE_MESSAGE_KEYS,
  averageRate,
  requestPath,
  requestRoute,
  type RequestRecord,
} from '../model';
import { DetailTimeline } from './detail-timeline';
import type { TimelineStep } from './detail-timeline';
import { MethodIcon } from './method-icon';
import useStyles from '../style';

interface ConnectionDetailProps {
  record: RequestRecord;
  onCopy: (text: string) => void;
  onOnlyHost: (host: string) => void;
  onHideHost: (host: string) => void;
}

type DetailTab = 'timeline' | 'info';

export function ConnectionDetail({
  record,
  onCopy,
  onOnlyHost,
  onHideHost,
}: ConnectionDetailProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const [detailTab, setDetailTab] = useState<DetailTab>('timeline');

  const route = requestRoute(record);
  const failed = route === 'error';
  const path = requestPath(record.url);
  const host = record.host || record.url;
  const routeLabel = t(ROUTE_MESSAGE_KEYS[route]);
  const statusText = failed ? t('pages.requests.route.error') : `HTTP ${record.status}`;
  const avgDown = averageRate(record.bytes_received, record.elapsed_ms);
  const avgUp = averageRate(record.bytes_sent, record.elapsed_ms);

  const menuItems: MenuProps['items'] = [
    { key: 'copyUrl', icon: <CopyOutlined />, label: t('pages.requests.detail.copyUrl') },
    { key: 'copyHost', icon: <CopyOutlined />, label: t('pages.requests.detail.copyHost') },
    { type: 'divider' },
    { key: 'onlyHost', icon: <SearchOutlined />, label: t('pages.requests.detail.onlyHost') },
    { key: 'hideHost', icon: <EyeInvisibleOutlined />, label: t('pages.requests.detail.hide') },
  ];

  const handleMenu: MenuProps['onClick'] = ({ key }) => {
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

  const timelineSteps: TimelineStep[] = [
    {
      key: 'request',
      title: `${record.method} ${path}`,
      pills: [t('pages.requests.detail.timeline.request')],
      time: formatClockTime(record.timestamp_ms, true),
    },
    {
      key: 'route',
      title: routeLabel,
      pills: [t('pages.requests.detail.timeline.route')],
    },
    failed
      ? {
          key: 'response',
          title: t('pages.requests.detail.timeline.failed'),
          detail: record.error ?? undefined,
          time: formatLatency(record.elapsed_ms),
          timeTone: 'danger',
          active: true,
        }
      : {
          key: 'response',
          title: `HTTP ${record.status}`,
          pills: [
            t('pages.requests.detail.timeline.download', {
              value: formatBytes(record.bytes_received),
            }),
            t('pages.requests.detail.timeline.upload', {
              value: formatBytes(record.bytes_sent),
            }),
          ],
          time: formatLatency(record.elapsed_ms),
          active: true,
        },
  ];

  const chainSteps: TimelineStep[] = [
    {
      key: 'client',
      title: t('pages.requests.detail.sourceName'),
      pills: [t('pages.requests.detail.source')],
    },
    {
      key: 'route',
      title: routeLabel,
      pills: [t('pages.requests.detail.routeLabel')],
    },
    {
      key: 'result',
      title: statusText,
      pills: [t('pages.requests.detail.result')],
      time: formatLatency(record.elapsed_ms),
      timeTone: failed ? 'danger' : 'success',
      active: true,
    },
  ];

  return (
    <section className={cx(styles.card, styles.detailCard)}>
      <div className={styles.detailHeader}>
        <span className={cx(styles.detailIcon, failed && styles.detailIconError)}>
          <MethodIcon method={record.method} />
          <span className={cx(styles.rowDot, failed ? styles.rowDotError : styles.rowDotOk)} />
        </span>
        <div className={styles.detailTitleBlock}>
          <div className={styles.detailTitle} title={host}>
            {host}
          </div>
          <div className={styles.detailTags}>
            <span className={styles.metaPill}>{record.method}</span>
            <span className={cx(styles.metaPill, failed && styles.metaPillError)}>
              {routeLabel}
            </span>
            <span className={styles.metaPill}>
              {t('pages.requests.detail.active', { value: formatLatency(record.elapsed_ms) })}
            </span>
          </div>
        </div>
        <div className={styles.detailActions}>
          <Tooltip title={t('pages.requests.detail.hideHost')}>
            <Button
              type="text"
              shape="circle"
              danger
              icon={<StopOutlined />}
              aria-label={t('pages.requests.detail.hideHost')}
              onClick={() => onHideHost(host)}
            />
          </Tooltip>
          <Dropdown
            trigger={['click']}
            placement="bottomRight"
            menu={{ items: menuItems, onClick: handleMenu }}
          >
            <Button
              type="text"
              shape="circle"
              icon={<MoreOutlined />}
              aria-label={t('pages.requests.detail.more')}
            />
          </Dropdown>
        </div>
      </div>

      <div className={styles.segment}>
        <button
          type="button"
          className={cx(
            styles.segmentButton,
            detailTab === 'timeline' && styles.segmentActive,
          )}
          onClick={() => setDetailTab('timeline')}
        >
          {t('pages.requests.detail.timeline')}
        </button>
        <button
          type="button"
          className={cx(styles.segmentButton, detailTab === 'info' && styles.segmentActive)}
          onClick={() => setDetailTab('info')}
        >
          {t('pages.requests.detail.info')}
        </button>
      </div>

      {detailTab === 'timeline' ? (
        <div className={styles.panel}>
          <DetailTimeline steps={timelineSteps} />
        </div>
      ) : (
        <div className={styles.detailSections}>
          <div>
            <h3 className={styles.sectionTitle}>{t('pages.requests.detail.chain')}</h3>
            <div className={styles.panel}>
              <DetailTimeline steps={chainSteps} />
            </div>
          </div>
          <div>
            <h3 className={styles.sectionTitle}>{t('pages.requests.detail.trafficTitle')}</h3>
            <div className={styles.trafficGrid}>
              <div className={styles.trafficTile}>
                <span className={styles.trafficTileLabel}>
                  <ArrowDownOutlined /> {t('pages.requests.detail.download')}
                </span>
                <span className={styles.trafficTileValue}>
                  {formatBytes(record.bytes_received)}
                </span>
                <span className={styles.trafficTileSub}>
                  {avgDown === null ? '—' : formatRate(avgDown)}
                </span>
              </div>
              <div className={styles.trafficTile}>
                <span className={styles.trafficTileLabel}>
                  <ArrowUpOutlined /> {t('pages.requests.detail.upload')}
                </span>
                <span className={styles.trafficTileValue}>
                  {formatBytes(record.bytes_sent)}
                </span>
                <span className={styles.trafficTileSub}>
                  {avgUp === null ? '—' : formatRate(avgUp)}
                </span>
              </div>
            </div>
          </div>
          <div>
            <h3 className={styles.sectionTitle}>{t('pages.requests.detail.address')}</h3>
            <div className={styles.kvPanel}>
              <div className={styles.kvRow}>
                <span className={styles.kvLabel}>{t('pages.requests.detail.url')}</span>
                <span className={cx(styles.kvValue, styles.kvValueBreak)}>{record.url}</span>
              </div>
              <div className={styles.kvRow}>
                <span className={styles.kvLabel}>{t('pages.requests.detail.host')}</span>
                <span className={styles.kvValue}>{record.host || '—'}</span>
              </div>
              <div className={styles.kvRow}>
                <span className={styles.kvLabel}>{t('pages.requests.detail.method')}</span>
                <span className={styles.kvValue}>{record.method}</span>
              </div>
              <div className={styles.kvRow}>
                <span className={styles.kvLabel}>
                  {t('pages.requests.detail.statusCode')}
                </span>
                <span className={cx(styles.kvValue, failed && styles.routeError)}>
                  {failed ? t('pages.requests.route.error') : (record.status ?? '—')}
                </span>
              </div>
              {failed && record.error && (
                <div className={styles.kvRow}>
                  <span className={styles.kvLabel}>{t('pages.requests.detail.error')}</span>
                  <span className={cx(styles.kvValue, styles.kvValueBreak, styles.routeError)}>
                    {record.error}
                  </span>
                </div>
              )}
              <div className={styles.kvRow}>
                <span className={styles.kvLabel}>{t('pages.requests.detail.duration')}</span>
                <span className={styles.kvValue}>{formatLatency(record.elapsed_ms)}</span>
              </div>
              <div className={styles.kvRow}>
                <span className={styles.kvLabel}>{t('pages.requests.detail.time')}</span>
                <span className={styles.kvValue}>
                  {formatClockTime(record.timestamp_ms, true)}
                </span>
              </div>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
