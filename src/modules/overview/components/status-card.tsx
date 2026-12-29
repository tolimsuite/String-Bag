import { useTranslation } from '@/locales';
import {
  CloudServerOutlined,
  LoadingOutlined,
  PoweroffOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { AnimatedNumber } from '@/components';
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
  const benchmark = active && acceleration ? acceleration.optimization.benchmark : null;
  const speedupPercent = benchmark && benchmark.speedup_percent > 0 ? benchmark.speedup_percent : null;
  const optimization = active && acceleration ? acceleration.optimization : null;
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
    const speedup = info.optimization.benchmark?.speedup_percent ?? 0;
    if (info.failed > 0) {
      if (speedup > 0) {
        message.warning(
          t('pages.overview.status.startedPartialWithSpeedup', {
            applied: info.applied,
            failed: info.failed,
            value: speedup.toFixed(0),
          }),
        );
        return;
      }
      message.warning(
        t('pages.overview.status.startedPartial', {
          applied: info.applied,
          failed: info.failed,
        }),
      );
      return;
    }
    if (speedup > 0) {
      message.success(
        t('pages.overview.status.startedWithSpeedup', { value: speedup.toFixed(0) }),
      );
      return;
    }
    message.success(t('pages.overview.status.started'));
  };

  const optimizationDetail =
    optimization && optimization.strategy
      ? t('pages.overview.status.optimizationDetail', {
          strategy: optimization.strategy,
          rtt: optimization.rtt_ms === null ? '—' : optimization.rtt_ms.toFixed(2),
          bandwidth: (optimization.bandwidth_bps / 1_000_000).toFixed(1),
          pacing: (optimization.pacing_rate_bps / 1_000_000).toFixed(1),
        })
      : null;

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
              {speedupPercent !== null && (
                <span className={cx(styles.statusTag, styles.statusTagBoost)}>
                  <ThunderboltOutlined />
                  +<AnimatedNumber value={speedupPercent} decimals={0} suffix="%" duration={1.1} />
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
          <Tooltip title={optimizationDetail}>
            <div className={styles.statusStat}>
              <span className={styles.statusStatLabel}>
                {t('pages.overview.status.cycles')}
              </span>
              <span className={styles.statusStatValue}>
                {cycles === null ? (
                  '--'
                ) : (
                  <AnimatedNumber value={cycles} decimals={0} duration={0.35} />
                )}
              </span>
            </div>
          </Tooltip>
        </div>
      </div>
    </section>
  );
}
