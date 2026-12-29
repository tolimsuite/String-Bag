import { PageHeader, PillTabs, Reveal, type PillTabOption } from '@/components';
import { useTranslation } from '@/locales';
import { formatDuration } from '@/utils';
import {
  CameraOutlined,
  ReloadOutlined,
  SlidersOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { Alert, Button, Tooltip } from 'antd';
import { useState } from 'react';
import type { ReactElement } from 'react';

import { ProfilesSection } from './components/profiles-section';
import { SnapshotPanel } from './components/snapshot-panel';
import { TunableList } from './components/tunable-list';
import { useTuningConfig } from './hooks/use-tuning-config';
import type { ConfigTab } from './model';
import useStyles from './style';

export default function ConfigPage(): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const config = useTuningConfig();
  const [tab, setTab] = useState<ConfigTab>('profiles');
  const { available, acceleration, overviewLoading, refreshing } = config;

  let statusLabel = t('pages.config.status.offline');
  let statusClass = styles.statusPillOffline;
  if (available) {
    if (acceleration) {
      if (acceleration.active) {
        statusLabel =
          acceleration.uptime_secs > 0
            ? t('pages.config.status.activeUptime', {
                uptime: formatDuration(acceleration.uptime_secs),
              })
            : t('pages.config.status.active');
        statusClass = styles.statusPillActive;
      } else {
        statusLabel = t('pages.config.status.inactive');
        statusClass = styles.statusPillInactive;
      }
    } else if (overviewLoading) {
      statusLabel = t('pages.config.status.loading');
      statusClass = styles.statusPillLoading;
    } else {
      statusLabel = t('pages.config.status.unknown');
      statusClass = styles.statusPillInactive;
    }
  }

  const tabOptions: PillTabOption<ConfigTab>[] = [
    {
      key: 'profiles',
      label: t('pages.config.tab.profiles'),
      icon: <ThunderboltOutlined />,
    },
    {
      key: 'tunables',
      label: t('pages.config.tab.tunables'),
      icon: <SlidersOutlined />,
    },
    {
      key: 'snapshots',
      label: t('pages.config.tab.snapshots'),
      icon: <CameraOutlined />,
    },
  ];

  return (
    <div className={styles.page}>
      <Reveal>
        <div className={styles.headerBlock}>
          <PageHeader
            title={t('pages.config.title')}
            actions={
              <Tooltip title={t('pages.config.refresh')}>
                <Button
                  className={styles.refreshButton}
                  icon={<ReloadOutlined />}
                  loading={refreshing}
                  disabled={!available}
                  aria-label={t('pages.config.refresh')}
                  onClick={() => void config.refreshAll()}
                >
                  {t('pages.config.refresh')}
                </Button>
              </Tooltip>
            }
          >
            <span className={cx(styles.statusPill, statusClass)}>
              <span className={styles.statusDot} />
              {statusLabel}
            </span>
          </PageHeader>
          <p className={styles.pageSubtitle}>{t('pages.config.subTitle')}</p>
        </div>
      </Reveal>

      {!available && (
        <Reveal delay={0.04}>
          <Alert
            type="info"
            showIcon
            title={t('pages.config.offline.title')}
            description={t('pages.config.offline.description')}
          />
        </Reveal>
      )}

      <Reveal delay={0.06}>
        <PillTabs
          options={tabOptions}
          value={tab}
          onChange={setTab}
          ariaLabel={t('pages.config.tabs.label')}
          stretch
        />
      </Reveal>

      <Reveal key={tab} delay={0.08} className={styles.tabContent}>
        {tab === 'profiles' && <ProfilesSection state={config} />}
        {tab === 'tunables' && <TunableList state={config} />}
        {tab === 'snapshots' && <SnapshotPanel state={config} />}
      </Reveal>
    </div>
  );
}
