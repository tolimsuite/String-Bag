import { useTranslation } from '@/locales';
import { CloudServerOutlined, LoadingOutlined, PoweroffOutlined } from '@ant-design/icons';
import { App, Tooltip } from 'antd';
import type { ReactElement } from 'react';

import {
  formatDuration,
  formatPlatform,
  type OverviewSnapshot,
  type ToggleAccelerationResult,
} from '../model';
import useStyles from '../style';

interface StatusCardProps {
  snapshot: OverviewSnapshot | null;
  connected: boolean;
  toggling: boolean;
  onToggleAcceleration: () => Promise<ToggleAccelerationResult>;
}

export function StatusCard({
  snapshot,
  connected,
  toggling,
  onToggleAcceleration,
}: StatusCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { message } = App.useApp();
  const acceleration = snapshot?.acceleration ?? null;
  const active = connected && acceleration?.active === true;
  const hostname = snapshot?.hostname || '--';
  const version = snapshot ? `v${snapshot.app_version}` : '--';
  const uptime = active && acceleration ? formatDuration(acceleration.uptime_secs) : '00:00:00';
  const cycles = active && acceleration ? acceleration.optimization.cycles : null;
  const toggleLabel = t(active ? 'pages.overview.status.stop' : 'pages.overview.status.start');
  const badgeLabel = t(
    active
      ? 'pages.overview.status.running'
      : connected
        ? 'pages.overview.status.stopped'
        : 'pages.overview.status.offline',
  );

  const handleToggle = async () => {
    const result = await onToggleAcceleration();
    if (result.error) {
      message.error(result.error);
      return;
    }
    const info = result.info;
    if (!info) {
      return;
    }
    if (!info.active) {
      message.success(t('pages.overview.status.stoppedDone'));
      return;
    }
    if (info.failed > 0) {
      message.warning(
        t('pages.overview.status.startedPartial', {
          applied: info.applied,
          failed: info.failed,
        }),
      );
      return;
    }
    message.success(t('pages.overview.status.started'));
  };

  return (
    <section className={cx(styles.card, styles.statusCard)}>
      <div className={styles.statusContent}>
        <div className={styles.cardTitleRow}>
          <span className={styles.cardTitle}>
            <CloudServerOutlined className={styles.titleIcon} />
            {t('pages.overview.status.title')}
          </span>
          <span className={cx(styles.statusBadge, !active && styles.statusBadgeOffline)}>
            <span className={styles.statusBadgeDot} />
            {badgeLabel}
          </span>
        </div>

        <div className={styles.statusMain}>
          <div className={styles.statusIdentity}>
            <div className={styles.statusHost} title={hostname}>
              {hostname}
            </div>
            <div className={styles.statusTags}>
              <span className={styles.statusTag}>{t('pages.overview.status.local')}</span>
              {snapshot && (
                <span className={cx(styles.statusTag, styles.statusTagAccent)}>
                  {formatPlatform(snapshot.platform)}
                </span>
              )}
            </div>
          </div>
          <Tooltip title={toggleLabel}>
            <button
              type="button"
              className={cx(styles.powerButton, !active && styles.powerButtonPaused)}
              aria-label={toggleLabel}
              aria-pressed={active}
              disabled={toggling || !connected}
              onClick={() => void handleToggle()}
            >
              <span
                className={cx(
                  styles.powerButtonInner,
                  !active && styles.powerButtonInnerPaused,
                )}
              >
                {toggling ? <LoadingOutlined spin /> : <PoweroffOutlined />}
              </span>
            </button>
          </Tooltip>
        </div>

        <div className={styles.statusFooter}>
          <div className={styles.statusStat}>
            <span className={styles.statusStatLabel}>
              {t('pages.overview.status.uptime')}
            </span>
            <span className={styles.statusStatValue}>{uptime}</span>
          </div>
          <div className={styles.statusStat}>
            <span className={styles.statusStatLabel}>
              {t('pages.overview.status.version')}
            </span>
            <span className={styles.statusStatValue}>{version}</span>
          </div>
          <div className={styles.statusStat}>
            <span className={styles.statusStatLabel}>
              {t('pages.overview.status.cycles')}
            </span>
            <span className={styles.statusStatValue}>{cycles ?? '--'}</span>
          </div>
        </div>
      </div>
    </section>
  );
}
