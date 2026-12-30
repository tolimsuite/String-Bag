import { AnimatedNumber } from '@/components';
import { useTranslation } from '@/locales';
import {
  CloudServerOutlined,
  ExclamationCircleOutlined,
  LoadingOutlined,
  PoweroffOutlined,
  SafetyCertificateOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { App, Button, Tooltip } from 'antd';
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
  elevating: boolean;
  onToggleAcceleration: () => Promise<ToggleAccelerationResult>;
  onElevate: () => Promise<void>;
}

export function StatusCard({
  snapshot,
  connected,
  toggling,
  elevating,
  onToggleAcceleration,
  onElevate,
}: StatusCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { modal } = App.useApp();
  const acceleration = snapshot?.acceleration ?? null;
  const active = connected && acceleration?.active === true;
  const hostname = snapshot?.hostname || '--';
  const uptime = active && acceleration ? formatDuration(acceleration.uptime_secs) : '00:00:00';
  const cycles = active && acceleration ? acceleration.optimization.cycles : null;
  const benchmark = active && acceleration ? acceleration.optimization.benchmark : null;
  const speedupPercent =
    benchmark && benchmark.speedup_percent > 0 ? benchmark.speedup_percent : null;
  const optimization = active && acceleration ? acceleration.optimization : null;
  const pendingCount =
    active && acceleration ? acceleration.failed + acceleration.unsupported : 0;
  const optimized = active && acceleration ? acceleration.applied : null;
  const toggleLabel = t(active ? 'pages.overview.status.stop' : 'pages.overview.status.start');
  const badgeLabel = t(
    active
      ? 'pages.overview.status.running'
      : connected
        ? 'pages.overview.status.stopped'
        : 'pages.overview.status.offline',
  );

  const handlePower = () => {
    if (active) {
      void onToggleAcceleration();
      return;
    }
    modal.confirm({
      title: t('pages.overview.status.confirmTitle'),
      icon: <ThunderboltOutlined className={styles.confirmIcon} />,
      width: 480,
      content: (
        <div className={styles.confirmBody}>
          <p className={styles.confirmLead}>{t('pages.overview.status.confirmLead')}</p>
          <ul className={styles.confirmList}>
            <li>{t('pages.overview.status.confirmBullet1')}</li>
            <li>{t('pages.overview.status.confirmBullet2')}</li>
            <li>{t('pages.overview.status.confirmBullet3')}</li>
          </ul>
          <p className={styles.confirmNote}>{t('pages.overview.status.confirmNote')}</p>
        </div>
      ),
      okText: t('pages.overview.status.confirmOk'),
      cancelText: t('pages.overview.status.confirmCancel'),
      onOk: () => onToggleAcceleration(),
    });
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

  const benchmarkDetail = benchmark
    ? t('pages.overview.status.benchmarkDetail', {
        baseline: benchmark.baseline_ms.toFixed(1),
        accelerated: benchmark.accelerated_ms.toFixed(1),
        speedup: benchmark.speedup_percent.toFixed(1),
      })
    : undefined;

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
                <Tooltip title={benchmarkDetail}>
                  <span className={cx(styles.statusTag, styles.statusTagBoost)}>
                    <ThunderboltOutlined />
                    +<AnimatedNumber value={speedupPercent} decimals={0} suffix="%" duration={1.1} />
                  </span>
                </Tooltip>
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
              onClick={handlePower}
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

        {active && pendingCount > 0 && (
          <div className={styles.authBanner}>
            <span className={styles.authBannerText}>
              <ExclamationCircleOutlined />
              {t('pages.overview.status.authPending', { count: pendingCount })}
            </span>
            <Button
              size="small"
              type="primary"
              icon={<SafetyCertificateOutlined />}
              loading={elevating}
              onClick={() => void onElevate()}
            >
              {t('pages.overview.status.authorizeNow')}
            </Button>
          </div>
        )}

        <div className={styles.statusFooter}>
          <div className={styles.statusStat}>
            <span className={styles.statusStatLabel}>
              {t('pages.overview.status.uptime')}
            </span>
            <span className={styles.statusStatValue}>{uptime}</span>
          </div>
          <div className={styles.statusStat}>
            <span className={styles.statusStatLabel}>
              {t('pages.overview.status.optimizedParams')}
            </span>
            <span className={styles.statusStatValue}>
              {optimized === null ? (
                '--'
              ) : (
                <>
                  <AnimatedNumber value={optimized} decimals={0} duration={0.5} />
                  <span className={styles.statusStatUnit}>
                    {' '}
                    {t('pages.overview.status.items')}
                  </span>
                </>
              )}
            </span>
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
