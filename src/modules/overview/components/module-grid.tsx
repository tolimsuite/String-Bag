import { useTranslation } from '@/locales';
import { Card, Col, Row, Tag, Typography } from 'antd';
import type { ReactElement } from 'react';

import { BACKEND_MODULES } from '../model';
import useStyles from '../style';

export function ModuleGrid(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();

  return (
    <Card title={t('pages.home.modules.title')}>
      <Row gutter={[12, 12]}>
        {BACKEND_MODULES.map((module) => (
          <Col key={module.name} xs={24} sm={12} lg={8} xl={6}>
            <div className={styles.module}>
              <div className={styles.moduleHeader}>
                <Typography.Text strong>{module.name}</Typography.Text>
                <Tag>{t('pages.home.modules.count', { count: module.count })}</Tag>
              </div>
              <Typography.Text type="secondary">{t(module.descKey)}</Typography.Text>
            </div>
          </Col>
        ))}
      </Row>
    </Card>
  );
}
