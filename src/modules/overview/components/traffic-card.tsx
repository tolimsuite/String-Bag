import { useTranslation } from '@/locales';
import { AnimatedNumber } from '@/components';
import { ArrowDownOutlined, ArrowUpOutlined } from '@ant-design/icons';
import { theme } from 'antd';
import type { ReactElement } from 'react';

import { formatBytes, formatRate, splitRate, type TrafficSeries } from '../model';
import { Sparkline } from '@/components/sparkline';
import useStyles from '../style';

interface TrafficCardProps {
  direction: 'up' | 'down';
  series: TrafficSeries;
  available: boolean;
}

export function TrafficCard({ direction, series, available }: TrafficCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { token } = theme.useToken();
  const isUpload = direction === 'up';
  const split = available ? splitRate(series.rate) : { value: '--', unit: '' };
  const peak = available ? formatRate(series.peak) : '--';
  const total = available ? formatBytes(series.total) : '--';
  const color = isUpload ? token.colorPrimaryBorder : token.colorPrimary;

  return (
    <section className={cx(styles.card, styles.trafficCard)}>
      <div className={styles.trafficBody}>
        <div className={styles.cardTitleRowBetween}>
          <span className={styles.cardTitle}>
            {isUpload ? (
              <ArrowUpOutlined className={styles.titleIcon} />
            ) : (
              <ArrowDownOutlined className={styles.titleIcon} />
            )}
            {t(isUpload ? 'pages.overview.upload.title' : 'pages.overview.download.title')}
          </span>
          <span className={styles.trafficPeak}>
            {t('pages.overview.traffic.peak', { value: peak })}
          </span>
        </div>
        <div className={styles.trafficValueRow}>
          {available && Number.isFinite(Number(split.value)) ? (
            <AnimatedNumber
              className={styles.trafficValue}
              value={Number(split.value)}
              decimals={split.value.includes('.') ? 1 : 0}
              duration={0.45}
            />
          ) : (
            <span className={styles.trafficValue}>{split.value}</span>
          )}
          {split.unit && <span className={styles.trafficUnit}>{split.unit}</span>}
        </div>
        <div className={styles.trafficTotal}>
          {t('pages.overview.traffic.total', { value: total })}
        </div>
      </div>
      <div className={styles.sparklineWrap}>
        <Sparkline data={series.history} color={color} />
      </div>
    </section>
  );
}
