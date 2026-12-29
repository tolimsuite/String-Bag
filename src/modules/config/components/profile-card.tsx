import { SurfaceCard } from '@/components';
import { useTranslation } from '@/locales';
import {
  ExperimentOutlined,
  PlayCircleOutlined,
  RocketOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { Button } from 'antd';
import type { ReactElement } from 'react';

import { profileDisplayName, type TuningProfile } from '../model';
import useStyles from '../style';

interface ProfileCardProps {
  profile: TuningProfile;
  applying: boolean;
  disabled: boolean;
  onApply: (profile: TuningProfile) => void;
}

export function ProfileCard({
  profile,
  applying,
  disabled,
  onApply,
}: ProfileCardProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const displayName = profileDisplayName(profile.name, t);

  const icon =
    profile.name === 'throughput' ? (
      <RocketOutlined />
    ) : profile.name === 'low_latency' ? (
      <ThunderboltOutlined />
    ) : (
      <ExperimentOutlined />
    );

  return (
    <SurfaceCard className={styles.profileCard}>
      <div className={styles.profileHeader}>
        <div className={styles.profileIdentity}>
          <span className={styles.profileIcon}>{icon}</span>
          <div className={styles.profileNames}>
            <div className={styles.profileNameRow}>
              <span className={styles.profileName}>{displayName}</span>
              <span className={styles.profileCode}>{profile.name}</span>
            </div>
          </div>
        </div>
        <Button
          type="primary"
          icon={<PlayCircleOutlined />}
          loading={applying}
          disabled={disabled}
          className={styles.primaryButton}
          onClick={() => onApply(profile)}
        >
          {applying ? t('pages.config.profiles.applying') : t('pages.config.profiles.apply')}
        </Button>
      </div>

      {profile.description && <p className={styles.profileDescription}>{profile.description}</p>}

      <div className={styles.profileSettings}>
        <div className={styles.profileSettingsHeader}>
          <span>{t('pages.config.profiles.settingsTitle')}</span>
          <span className={styles.profileSettingsCount}>
            {t('pages.config.profiles.settingsCount', { count: profile.settings.length })}
          </span>
        </div>
        <div className={styles.settingsList}>
          {profile.settings.map((setting) => (
            <div key={setting.key} className={styles.settingRow}>
              <span className={styles.settingKey}>{setting.key}</span>
              <span className={styles.settingValue}>{setting.value}</span>
            </div>
          ))}
        </div>
      </div>
    </SurfaceCard>
  );
}
