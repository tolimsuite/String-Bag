import { useTranslation } from '@/locales';
import { formatClockTime, formatLatency } from '@/utils';
import {
  CopyOutlined,
  EyeInvisibleOutlined,
  MoreOutlined,
  RightOutlined,
  SearchOutlined,
} from '@ant-design/icons';
import { Button, Dropdown } from 'antd';
import type { MenuProps } from 'antd';
import type { ReactElement } from 'react';

import {
  ROUTE_MESSAGE_KEYS,
  dnsRecordType,
  requestPath,
  requestRoute,
  type DnsRecord,
  type RequestRecord,
} from '../model';
import { MethodIcon } from './method-icon';
import useStyles from '../style';

const RELATED_LIMIT = 4;

interface DnsDetailProps {
  record: DnsRecord;
  relatedRequests: RequestRecord[];
  onSelectRelated: (record: RequestRecord) => void;
  onCopy: (text: string) => void;
  onOnlyHost: (host: string) => void;
  onHideHost: (host: string) => void;
}

export function DnsDetail({
  record,
  relatedRequests,
  onSelectRelated,
  onCopy,
  onOnlyHost,
  onHideHost,
}: DnsDetailProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const type = dnsRecordType(record);
  const related = relatedRequests.slice(0, RELATED_LIMIT);

  const menuItems: MenuProps['items'] = [
    { key: 'copyHost', icon: <CopyOutlined />, label: t('pages.requests.detail.copyHost') },
    { key: 'onlyHost', icon: <SearchOutlined />, label: t('pages.requests.detail.onlyHost') },
    { key: 'hideHost', icon: <EyeInvisibleOutlined />, label: t('pages.requests.detail.hide') },
  ];

  const handleMenu: MenuProps['onClick'] = ({ key }) => {
    if (key === 'copyHost') {
      onCopy(record.host);
    } else if (key === 'onlyHost') {
      onOnlyHost(record.host);
    } else if (key === 'hideHost') {
      onHideHost(record.host);
    }
  };

  return (
    <section className={cx(styles.card, styles.detailCard)}>
      <div className={styles.detailHeader}>
        <span className={styles.dnsBadgeLarge}>{type}</span>
        <div className={styles.detailTitleBlock}>
          <div className={styles.detailTitle} title={record.host}>
            {record.host}
          </div>
          <div className={styles.detailTags}>
            <span className={styles.metaPill}>{t('pages.requests.dns.initiatorSystem')}</span>
            <span className={styles.metaPill}>
              {formatClockTime(record.timestamp_ms, true)}
            </span>
            <span className={cx(styles.metaPill, !record.ok && styles.metaPillError)}>
              {formatLatency(record.elapsed_ms)}
            </span>
          </div>
        </div>
        <div className={styles.detailActions}>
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

      {related.length > 0 && (
        <div className={styles.detailSection}>
          <h3 className={styles.sectionTitle}>
            {t('pages.requests.dns.related', { count: relatedRequests.length })}
          </h3>
          <div className={styles.relatedList}>
            {related.map((request) => {
              const route = requestRoute(request);
              const failed = route === 'error';
              return (
                <button
                  key={request.id}
                  type="button"
                  className={styles.relatedItem}
                  onClick={() => onSelectRelated(request)}
                >
                  <span className={cx(styles.rowIcon, failed && styles.rowIconError)}>
                    <MethodIcon method={request.method} />
                  </span>
                  <span className={styles.relatedMain}>
                    <span className={styles.relatedTitle} title={request.url}>
                      {request.method} {requestPath(request.url)}
                    </span>
                    <span className={styles.relatedMeta}>
                      <span className={cx(styles.metaPill, failed && styles.metaPillError)}>
                        {t(ROUTE_MESSAGE_KEYS[route])}
                      </span>
                      <span className={styles.metaPill}>
                        {formatLatency(request.elapsed_ms)}
                      </span>
                      <span className={styles.metaPill}>
                        {t('pages.requests.dns.completed')}
                      </span>
                    </span>
                  </span>
                  <RightOutlined className={styles.relatedChevron} />
                </button>
              );
            })}
          </div>
        </div>
      )}

      <div className={styles.detailSection}>
        <h3 className={styles.sectionTitle}>{t('pages.requests.dns.query')}</h3>
        <div className={styles.kvPanel}>
          <div className={styles.kvRow}>
            <span className={styles.kvLabel}>{t('pages.requests.dns.recordType')}</span>
            <span className={styles.kvValue}>{type}</span>
          </div>
          <div className={styles.kvRow}>
            <span className={styles.kvLabel}>{t('pages.requests.dns.initiator')}</span>
            <span className={styles.kvValue}>{t('pages.requests.dns.initiatorSystem')}</span>
          </div>
          <div className={styles.kvRow}>
            <span className={styles.kvLabel}>{t('pages.requests.dns.results')}</span>
            <span className={cx(styles.kvValue, styles.kvValueBreak)}>
              {record.addresses.length > 0 ? record.addresses.join(', ') : '—'}
            </span>
          </div>
          <div className={styles.kvRow}>
            <span className={styles.kvLabel}>{t('pages.requests.dns.latency')}</span>
            <span className={styles.kvValue}>{formatLatency(record.elapsed_ms)}</span>
          </div>
          <div className={styles.kvRow}>
            <span className={styles.kvLabel}>{t('pages.requests.dns.status')}</span>
            <span className={cx(styles.kvValue, !record.ok && styles.routeError)}>
              {record.ok ? t('pages.requests.dns.ok') : t('pages.requests.dns.failed')}
            </span>
          </div>
          {record.error && (
            <div className={styles.kvRow}>
              <span className={styles.kvLabel}>{t('pages.requests.dns.error')}</span>
              <span className={cx(styles.kvValue, styles.kvValueBreak, styles.routeError)}>
                {record.error}
              </span>
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
