import { useTranslation } from '@/locales';
import {
  LineChartOutlined,
  RocketOutlined,
  SafetyCertificateOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { Button, Modal, Tag } from 'antd';
import type { ReactElement } from 'react';

import useStyles from '../style';

interface OnboardingModalProps {
  open: boolean;
  starting: boolean;
  onStart: () => void;
  onLater: () => void;
}

export function OnboardingModal({
  open,
  starting,
  onStart,
  onLater,
}: OnboardingModalProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();

  const steps = [
    {
      key: 'start',
      icon: <ThunderboltOutlined />,
      title: t('pages.overview.onboarding.step1.title'),
      desc: t('pages.overview.onboarding.step1.desc'),
    },
    {
      key: 'authorize',
      icon: <SafetyCertificateOutlined />,
      title: t('pages.overview.onboarding.step2.title'),
      desc: t('pages.overview.onboarding.step2.desc'),
    },
    {
      key: 'optimize',
      icon: <LineChartOutlined />,
      title: t('pages.overview.onboarding.step3.title'),
      desc: t('pages.overview.onboarding.step3.desc'),
    },
  ];

  return (
    <Modal
      open={open}
      footer={null}
      onCancel={onLater}
      centered
      width={560}
      mask={{ closable: false }}
    >
      <div className={styles.onboardingHero}>
        <span className={styles.onboardingBadge}>
          <ThunderboltOutlined />
        </span>
        <h2 className={styles.onboardingTitle}>
          {t('pages.overview.onboarding.welcome')}
        </h2>
        <p className={styles.onboardingTagline}>
          {t('pages.overview.onboarding.tagline')}
        </p>
        <div className={styles.onboardingTags}>
          <Tag color="blue">{t('pages.overview.onboarding.feature.noDns')}</Tag>
          <Tag color="cyan">{t('pages.overview.onboarding.feature.boost')}</Tag>
          <Tag color="green">{t('pages.overview.onboarding.feature.restore')}</Tag>
        </div>
      </div>

      <div className={styles.onboardingSteps}>
        {steps.map((step, index) => (
          <div key={step.key} className={styles.onboardingStep}>
            <span className={styles.onboardingStepIcon}>{step.icon}</span>
            <div className={styles.onboardingStepBody}>
              <div className={styles.onboardingStepTitle}>
                {index + 1}. {step.title}
              </div>
              <div className={styles.onboardingStepDesc}>{step.desc}</div>
            </div>
          </div>
        ))}
      </div>

      <p className={styles.onboardingNote}>{t('pages.overview.onboarding.note')}</p>
      <div className={styles.onboardingActions}>
        <Button size="large" onClick={onLater}>
          {t('pages.overview.onboarding.later')}
        </Button>
        <Button
          size="large"
          type="primary"
          icon={<RocketOutlined />}
          loading={starting}
          onClick={onStart}
        >
          {t('pages.overview.onboarding.start')}
        </Button>
      </div>
    </Modal>
  );
}
