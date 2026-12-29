import { useTranslation } from '@/locales';
import { AnimatedNumber } from '@/components';
import { FileTextOutlined, ReloadOutlined, RightOutlined } from '@ant-design/icons';
import { Button, Tooltip } from 'antd';
import { history } from '@umijs/max';
import type { ReactElement } from 'react';

import { formatPlatform, type TuningSummary } from '../model';
import useStyles from '../style';

interface ConfigCardProps {
  platform: string | null;
  summary: TuningSummary | null;
  loading: boolean;
  onReload: () => void;
}

export function ConfigCard({
  platform,
  summary,
  loading,
  onReload,
}: ConfigCardProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const percent =
    summary && summary.total > 0
      ? Math.round((summary.supported / summary.total) * 100)
      : 0;
  const name = platform
    ? t('pages.overview.config.name', { platform: formatPlatform(platform) })
    : '--';
  const reloadLabel = t('pages.overview.config.reload');
  const openLabel = t('pages.overview.config.open');

  return (
    <section className={styles.card}>
      <div className={styles.cardTitleRowBetween}>
        <span className={styles.cardTitle}>
          <FileTextOutlined className={styles.titleIcon} />
          {t('pages.overview.config.title')}
        </span>
        <span className={styles.headerActions}>
          <Tooltip title={reloadLabel}>
            <Button
              type="text"
              shape="circle"
              size="small"
              aria-label={reloadLabel}
              icon={<ReloadOutlined />}
              loading={loading}
              onClick={onReload}
            />
          </Tooltip>
          <Button
            type="text"
            shape="circle"
            size="small"
            aria-label={openLabel}
            icon={<RightOutlined />}
            onClick={() => history.push('/config')}
          />
        </span>
      </div>

      <div className={styles.configNameRow}>
        <span className={styles.configName} title={name}>
          {name}
        </span>
        {summary && (
          <span className={styles.configHint}>
            {t('pages.overview.config.profiles', { count: summary.profiles })}
          </span>
        )}
      </div>

      <div className={styles.configValueRow}>
        <span className={styles.configPercent}>
          {summary ? (
            <AnimatedNumber value={percent} decimals={0} suffix="%" duration={0.6} />
          ) : (
            '--'
          )}
        </span>
        {summary && (
          <span className={styles.configTunables}>
            {t('pages.overview.config.tunables', {
              supported: summary.supported,
              total: summary.total,
            })}
          </span>
        )}
      </div>

      <div className={styles.progressRow}>
        <svg className={styles.progressWave} viewBox="0 0 36 12" aria-hidden="true">
          <path
            d="M 0 6 Q 3 0 6 6 T 12 6 T 18 6 T 24 6 T 30 6 T 36 6"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.5"
            strokeLinecap="round"
          />
        </svg>
        <div className={styles.progressTrack}>
          <div className={styles.progressFill} style={{ width: `${percent}%` }} />
          <span className={styles.progressDot} style={{ left: `${percent}%` }} />
        </div>
      </div>
    </section>
  );
}
