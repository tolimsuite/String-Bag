import { EmptyState, SurfaceCard } from '@/components';
import { useTranslation } from '@/locales';
import { HistoryOutlined, RollbackOutlined } from '@ant-design/icons';
import { Alert, App, Button, Spin } from 'antd';
import type { ReactElement } from 'react';

import type { TuningConfigController } from '../hooks/use-tuning-config';
import { profileDisplayName, reportCounts, type TuningProfile } from '../model';
import { ApplyReportView } from './apply-report-view';
import { ProfileCard } from './profile-card';
import { SnapshotPreview } from './snapshot-preview';
import useStyles from '../style';

interface ProfilesSectionProps {
  state: TuningConfigController;
}

export function ProfilesSection({ state }: ProfilesSectionProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { message } = App.useApp();
  const { available } = state;
  const { items: profiles, loading, error, reload } = state.profiles;
  const {
    applyingProfile,
    lastApplied,
    report,
    error: profileError,
    apply,
    rollback,
    clearError,
    clearReport,
  } = state.apply;
  const { restoring, capturing } = state.snapshots;
  const rollbackBusy = restoring === 'rollback';

  const handleApply = async (profile: TuningProfile) => {
    const result = await apply(profile);
    if (!result) {
      return;
    }
    const failed = reportCounts(result).failed;
    if (failed > 0) {
      message.warning(t('pages.config.profiles.applyPartial', { failed }));
    } else {
      message.success(t('pages.config.profiles.applyDone'));
    }
  };

  const handleRollback = async () => {
    const result = await rollback();
    if (!result) {
      return;
    }
    const failed = reportCounts(result).failed;
    if (failed > 0) {
      message.warning(t('pages.config.lastApplied.rollbackPartial', { failed }));
    } else {
      message.success(t('pages.config.lastApplied.rolledBack'));
    }
  };

  const loadErrorAlert = error && (
    <Alert
      type="error"
      showIcon
      title={t('pages.config.profiles.loadFailed')}
      description={error}
      action={
        <Button size="small" loading={loading} onClick={() => void reload()}>
          {t('pages.config.retry')}
        </Button>
      }
    />
  );

  return (
    <div className={styles.section}>
      <Alert type="info" showIcon title={t('pages.config.profiles.privilegeHint')} />

      {!available ? (
        <SurfaceCard className={styles.sectionCard}>
          <EmptyState description={t('pages.config.offline.empty')} />
        </SurfaceCard>
      ) : loading && profiles.length === 0 ? (
        <SurfaceCard className={styles.sectionCard}>
          <div className={styles.loadingBox}>
            <Spin />
            <span>{t('pages.config.profiles.loading')}</span>
          </div>
        </SurfaceCard>
      ) : error && profiles.length === 0 ? (
        <SurfaceCard className={styles.sectionCard}>{loadErrorAlert}</SurfaceCard>
      ) : profiles.length === 0 ? (
        <SurfaceCard className={styles.sectionCard}>
          <EmptyState description={t('pages.config.profiles.empty')} />
        </SurfaceCard>
      ) : (
        <>
          {loadErrorAlert}
          <div className={styles.profilesGrid}>
            {profiles.map((profile) => (
              <ProfileCard
                key={profile.name}
                profile={profile}
                applying={applyingProfile === profile.name}
                disabled={
                  !available ||
                  restoring !== null ||
                  capturing ||
                  (applyingProfile !== null && applyingProfile !== profile.name)
                }
                onApply={(item) => void handleApply(item)}
              />
            ))}
          </div>
        </>
      )}

      {profileError && (
        <Alert
          type="error"
          showIcon
          closable={{ onClose: clearError, 'aria-label': t('pages.config.close') }}
          title={t('pages.config.actionFailed')}
          description={profileError}
        />
      )}

      {lastApplied && (
        <SurfaceCard className={styles.lastAppliedCard}>
          <div className={styles.lastAppliedHeader}>
            <div className={styles.lastAppliedTitleBlock}>
              <span className={styles.lastAppliedIcon}>
                <HistoryOutlined />
              </span>
              <div>
                <div className={styles.lastAppliedTitleRow}>
                  <span className={styles.lastAppliedTitle}>
                    {t('pages.config.lastApplied.title')}
                  </span>
                  <span className={styles.metaPill}>
                    {t('pages.config.report.context.profile', {
                      name: profileDisplayName(lastApplied.profileName, t),
                    })}
                  </span>
                </div>
                <p className={styles.lastAppliedDesc}>{t('pages.config.lastApplied.desc')}</p>
              </div>
            </div>
            <Button
              icon={<RollbackOutlined />}
              className={styles.secondaryButton}
              loading={rollbackBusy}
              disabled={
                !available ||
                applyingProfile !== null ||
                capturing ||
                (restoring !== null && restoring !== 'rollback')
              }
              onClick={() => void handleRollback()}
            >
              {rollbackBusy
                ? t('pages.config.lastApplied.rollingBack')
                : t('pages.config.lastApplied.rollback')}
            </Button>
          </div>
          <SnapshotPreview snapshot={lastApplied.snapshot} compact />
        </SurfaceCard>
      )}

      {report && <ApplyReportView state={report} onDismiss={clearReport} />}
    </div>
  );
}
