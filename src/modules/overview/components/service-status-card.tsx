import { useTranslation } from '@/locales';
import {
  AimOutlined,
  DeploymentUnitOutlined,
  ExperimentOutlined,
  RightOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { Button } from 'antd';
import { history } from '@umijs/max';
import type { ReactElement, ReactNode } from 'react';

import { formatLatency, type ServiceHealth } from '../model';
import useStyles from '../style';

const SERVICE_ICONS: Record<ServiceHealth['key'], ReactNode> = {
  nest: <DeploymentUnitOutlined />,
  trochilus: <ExperimentOutlined />,
  queen: <ThunderboltOutlined />,
};

interface ServiceStatusCardProps {
  services: ServiceHealth[];
}

export function ServiceStatusCard({ services }: ServiceStatusCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const openLabel = t('pages.overview.services.open');

  return (
    <section className={styles.card}>
      <div className={styles.cardTitleRowBetween}>
        <span className={styles.cardTitle}>
          <AimOutlined className={styles.titleIcon} />
          {t('pages.overview.services.title')}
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

      <div className={styles.serviceList}>
        {services.map((service) => (
          <div key={service.key} className={styles.serviceRow}>
            <span className={styles.serviceIconBox}>
              {SERVICE_ICONS[service.key]}
              <span
                className={cx(
                  styles.serviceDot,
                  service.ok === true && styles.serviceDotOk,
                  service.ok === false && styles.serviceDotFail,
                )}
              />
            </span>
            <span className={styles.serviceName}>{service.name}</span>
            <span className={styles.serviceLanguage}>{service.language}</span>
            <span className={styles.serviceLatency}>{formatLatency(service.latency_ms)}</span>
          </div>
        ))}
      </div>
    </section>
  );
}
