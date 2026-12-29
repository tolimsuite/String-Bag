import { useTranslation } from '@/locales';
import {
  ApartmentOutlined,
  FunctionOutlined,
  NodeIndexOutlined,
  RightOutlined,
  RiseOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { Button, Empty } from 'antd';
import { history } from '@umijs/max';
import type { ReactElement, ReactNode } from 'react';

import { formatAlgorithmName, type CongestionDemo } from '../model';
import useStyles from '../style';

const ALGORITHM_ICONS: Record<string, ReactNode> = {
  reno: <RiseOutlined />,
  cubic: <FunctionOutlined />,
  bbr: <ThunderboltOutlined />,
};

interface PolicyCardProps {
  demos: CongestionDemo[] | null;
}

export function PolicyCard({ demos }: PolicyCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const openLabel = t('pages.overview.policy.open');

  return (
    <section className={cx(styles.card, styles.policyCard)}>
      <div className={styles.cardTitleRowBetween}>
        <span className={styles.cardTitle}>
          <ApartmentOutlined className={styles.titleIcon} />
          {t('pages.overview.policy.title')}
          <span className={styles.policyBadge}>{demos?.length ?? 0}</span>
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

      {demos && demos.length > 0 ? (
        <div className={styles.policyList}>
          {demos.map((demo) => (
            <div key={demo.kind} className={styles.policyItem}>
              <span className={styles.policyIconBox}>
                {ALGORITHM_ICONS[demo.kind] ?? <NodeIndexOutlined />}
              </span>
              <span className={styles.policyInfo}>
                <span className={styles.policyName}>{formatAlgorithmName(demo.kind)}</span>
                <span className={styles.policyDetail}>
                  {t('pages.overview.policy.detail', {
                    initial: demo.initial_window,
                    afterAck: demo.window_after_ack,
                  })}
                </span>
              </span>
            </div>
          ))}
        </div>
      ) : (
        <Empty
          image={Empty.PRESENTED_IMAGE_SIMPLE}
          description={t('pages.overview.policy.empty')}
        />
      )}
    </section>
  );
}
