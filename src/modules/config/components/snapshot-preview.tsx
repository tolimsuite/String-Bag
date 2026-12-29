import { EmptyState, KeyValuePanel } from '@/components';
import { useTranslation } from '@/locales';
import { formatPlatform } from '@/utils';
import { ClockCircleOutlined, DatabaseOutlined, DesktopOutlined } from '@ant-design/icons';
import type { ReactElement } from 'react';

import { formatTimestamp, type TuningSnapshot } from '../model';
import useStyles from '../style';

interface SnapshotPreviewProps {
  snapshot: TuningSnapshot;
  compact?: boolean;
  className?: string;
}

export function SnapshotPreview({
  snapshot,
  compact = false,
  className,
}: SnapshotPreviewProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const entries = Object.entries(snapshot.values);

  return (
    <div className={cx(styles.snapshotPreview, className)}>
      <div className={styles.metaRow}>
        <span className={styles.metaPill}>
          <DesktopOutlined className={styles.metaIcon} />
          {t('pages.config.snapshots.meta.platform')}: {formatPlatform(snapshot.platform)}
        </span>
        <span className={styles.metaPill}>
          <ClockCircleOutlined className={styles.metaIcon} />
          {t('pages.config.snapshots.meta.capturedAt')}: {formatTimestamp(snapshot.captured_at_unix)}
        </span>
        <span className={styles.metaPill}>
          <DatabaseOutlined className={styles.metaIcon} />
          {t('pages.config.snapshots.meta.entries')}: {entries.length}
        </span>
      </div>
      {!compact &&
        (entries.length === 0 ? (
          <EmptyState description={t('pages.config.snapshots.valuesEmpty')} />
        ) : (
          <div className={styles.valuesBlock}>
            <span className={styles.valuesTitle}>{t('pages.config.snapshots.valuesTitle')}</span>
            <div className={styles.valuesScroll}>
              <KeyValuePanel
                items={entries.map(([key, value]) => ({
                  label: <span className={styles.keyLabel}>{key}</span>,
                  value: <span className={styles.valueText}>{value}</span>,
                  wrap: true,
                }))}
              />
            </div>
          </div>
        ))}
    </div>
  );
}
