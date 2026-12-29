import { AnimatedNumber, EmptyState, StatTile, SurfaceCard } from '@/components';
import { useTranslation, type MessageKey } from '@/locales';
import { formatPlatform } from '@/utils';
import { CloseOutlined, FileDoneOutlined } from '@ant-design/icons';
import { Alert, Button, Tooltip } from 'antd';
import type { ReactElement } from 'react';

import {
  formatTimestamp,
  outcomeFailureMessage,
  outcomeStatusKind,
  profileDisplayName,
  reportCounts,
  type OutcomeStatus,
  type ReportState,
} from '../model';
import useStyles from '../style';

const STATUS_LABEL_KEYS: Record<OutcomeStatus, MessageKey> = {
  applied: 'pages.config.report.status.applied',
  unchanged: 'pages.config.report.status.unchanged',
  unsupported: 'pages.config.report.status.unsupported',
  failed: 'pages.config.report.status.failed',
};

interface ApplyReportViewProps {
  state: ReportState;
  onDismiss?: () => void;
}

export function ApplyReportView({ state, onDismiss }: ApplyReportViewProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { report } = state;
  const counts = reportCounts(report);

  const contextLabel =
    state.context === 'profile'
      ? t('pages.config.report.context.profile', {
          name: profileDisplayName(state.profileName ?? '', t),
        })
      : state.context === 'rollback'
        ? t('pages.config.report.context.rollback')
        : t('pages.config.report.context.restore');

  const statusClass: Record<OutcomeStatus, string> = {
    applied: styles.statusApplied,
    unchanged: styles.statusUnchanged,
    unsupported: styles.statusUnsupported,
    failed: styles.statusFailed,
  };

  return (
    <SurfaceCard className={styles.reportCard}>
      <div className={styles.reportHeader}>
        <div className={styles.reportTitleBlock}>
          <span className={styles.reportTitle}>
            <FileDoneOutlined className={styles.sectionTitleIcon} />
            {t('pages.config.report.title')}
          </span>
          <div className={styles.reportMeta}>
            <span className={styles.metaPill}>{contextLabel}</span>
            <span className={styles.metaPill}>
              {t('pages.config.report.total', { count: report.outcomes.length })}
            </span>
            {report.platform && (
              <span className={cx(styles.metaPill, styles.mono)}>
                {formatPlatform(report.platform)}
              </span>
            )}
            <span className={styles.metaPill}>{formatTimestamp(state.at)}</span>
          </div>
        </div>
        {onDismiss && (
          <Tooltip title={t('pages.config.report.dismiss')}>
            <Button
              type="text"
              shape="circle"
              size="small"
              icon={<CloseOutlined />}
              aria-label={t('pages.config.report.dismiss')}
              onClick={onDismiss}
            />
          </Tooltip>
        )}
      </div>

      <div className={styles.reportStats}>
        <StatTile
          label={t('pages.config.report.applied')}
          value={<AnimatedNumber value={counts.applied} />}
          tone={counts.applied > 0 ? 'success' : 'default'}
        />
        <StatTile
          label={t('pages.config.report.unchanged')}
          value={<AnimatedNumber value={counts.unchanged} />}
        />
        <StatTile
          label={t('pages.config.report.unsupported')}
          value={<AnimatedNumber value={counts.unsupported} />}
          tone={counts.unsupported > 0 ? 'primary' : 'default'}
        />
        <StatTile
          label={t('pages.config.report.failed')}
          value={<AnimatedNumber value={counts.failed} />}
          tone={counts.failed > 0 ? 'danger' : 'default'}
        />
      </div>

      {counts.failed > 0 && (
        <Alert
          type="error"
          showIcon
          title={t('pages.config.report.failureMessage', { failed: counts.failed })}
        />
      )}
      {counts.failed === 0 && report.outcomes.length > 0 && (
        <Alert
          type="success"
          showIcon
          title={t('pages.config.report.successMessage', { applied: counts.applied })}
        />
      )}
      {counts.unsupported > 0 && (
        <Alert
          type="warning"
          showIcon
          title={t('pages.config.report.unsupportedMessage', { count: counts.unsupported })}
        />
      )}

      {report.outcomes.length === 0 ? (
        <EmptyState description={t('pages.config.report.empty')} />
      ) : (
        <div className={styles.reportList}>
          {report.outcomes.map((outcome, index) => {
            const kind = outcomeStatusKind(outcome.status);
            const failure = outcomeFailureMessage(outcome.status);
            return (
              <div
                key={`${outcome.key}-${index}`}
                className={cx(styles.reportRow, kind === 'failed' && styles.reportRowFailed)}
              >
                <div className={styles.reportRowTop}>
                  <span className={styles.reportKey}>{outcome.key}</span>
                  <span className={cx(styles.statusTag, statusClass[kind])}>
                    {t(STATUS_LABEL_KEYS[kind])}
                  </span>
                </div>
                <div className={styles.reportRowMeta}>
                  <span className={styles.reportChange}>
                    {t('pages.config.report.change', {
                      previous: outcome.previous ?? '—',
                      requested: outcome.requested,
                    })}
                  </span>
                </div>
                {failure && <div className={styles.reportFailure}>{failure}</div>}
              </div>
            );
          })}
        </div>
      )}
    </SurfaceCard>
  );
}
