import { useTranslation } from '@/locales';
import { AnimatedNumber } from '@/components';
import { DatabaseOutlined, RightOutlined } from '@ant-design/icons';
import { Button } from 'antd';
import { history } from '@umijs/max';
import type { ReactElement } from 'react';

import { formatMegaBytes, type MemoryInfo } from '../model';
import useStyles from '../style';

interface MemoryCardProps {
  memory: MemoryInfo | null;
}

export function MemoryCard({ memory }: MemoryCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const total = memory?.total_bytes ?? 0;
  const app = memory?.app_bytes ?? 0;
  const kernel = memory?.kernel_bytes ?? 0;
  const appPercent = total > 0 ? (app / total) * 100 : 0;
  const kernelPercent = total > 0 ? (kernel / total) * 100 : 0;
  const openLabel = t('pages.overview.memory.open');

  return (
    <section className={styles.card}>
      <div className={styles.cardTitleRowBetween}>
        <span className={styles.cardTitle}>
          <DatabaseOutlined className={styles.titleIcon} />
          {t('pages.overview.memory.title')}
        </span>
        <Button
          type="text"
          shape="circle"
          size="small"
          aria-label={openLabel}
          icon={<RightOutlined />}
          onClick={() => history.push('/tools')}
        />
      </div>

      <div className={styles.memoryValueRow}>
        <span className={styles.memoryValue}>
          {memory ? (
            <AnimatedNumber
              value={Number(formatMegaBytes(total))}
              decimals={1}
              duration={0.6}
            />
          ) : (
            '--'
          )}
        </span>
        <span className={styles.memoryUnit}>MB</span>
      </div>

      <div className={styles.memoryBar}>
        <span className={styles.memoryBarApp} style={{ width: `${appPercent}%` }} />
        <span className={styles.memoryBarKernel} style={{ width: `${kernelPercent}%` }} />
      </div>

      <div className={styles.memoryLegend}>
        <div className={styles.memoryLegendRow}>
          <span className={cx(styles.legendDot, styles.legendDotApp)} />
          <span className={styles.legendLabel}>{t('pages.overview.memory.app')}</span>
          <span className={styles.legendValue}>
            {memory ? `${formatMegaBytes(app)} MB` : '--'}
          </span>
        </div>
        <div className={styles.memoryLegendRow}>
          <span className={cx(styles.legendDot, styles.legendDotKernel)} />
          <span className={styles.legendLabel}>{t('pages.overview.memory.kernel')}</span>
          <span className={styles.legendValue}>
            {memory ? `${formatMegaBytes(kernel)} MB` : '--'}
          </span>
        </div>
      </div>
    </section>
  );
}
