import { useTranslation } from '@/locales';
import {
  ApiOutlined,
  AppstoreOutlined,
  CodeOutlined,
  DeploymentUnitOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import { PageContainer } from '@ant-design/pro-components';
import { Card, Col, Row, Space, Statistic, Tag, Typography } from 'antd';
import type { ReactElement } from 'react';

import { ModuleGrid } from './components/module-grid';
import { RuntimePanel } from './components/runtime-panel';
import { useRuntimeInfo } from './hooks/use-runtime-info';
import { BACKEND_MODULES, STACKS, TOTAL_COMMANDS } from './model';
import useStyles from './style';

export default function HomePage(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { state, refresh } = useRuntimeInfo();

  return (
    <PageContainer
      title={t('pages.home.title')}
      subTitle={t('pages.home.subTitle')}
      extra={<Tag color="processing">{t('pages.home.badge')}</Tag>}
    >
      <Row gutter={[16, 16]}>
        <Col xs={12} md={6}>
          <Card variant="borderless">
            <Statistic
              title={t('pages.home.stats.commands')}
              value={TOTAL_COMMANDS}
              prefix={<ApiOutlined />}
            />
          </Card>
        </Col>
        <Col xs={12} md={6}>
          <Card variant="borderless">
            <Statistic
              title={t('pages.home.stats.modules')}
              value={BACKEND_MODULES.length}
              prefix={<AppstoreOutlined />}
            />
          </Card>
        </Col>
        <Col xs={12} md={6}>
          <Card variant="borderless">
            <Statistic
              title={t('pages.home.stats.languages')}
              value={3}
              suffix={t('pages.home.stats.languages.suffix')}
              prefix={<CodeOutlined />}
            />
          </Card>
        </Col>
        <Col xs={12} md={6}>
          <Card variant="borderless">
            <Statistic
              title={t('pages.home.stats.vendors')}
              value={3}
              suffix={t('pages.home.stats.vendors.suffix')}
              prefix={<DeploymentUnitOutlined />}
            />
          </Card>
        </Col>
      </Row>

      <Row gutter={[16, 16]} className={styles.section}>
        <Col xs={24} lg={15}>
          <RuntimePanel state={state} onRefresh={() => void refresh()} />
        </Col>
        <Col xs={24} lg={9}>
          <Card
            title={
              <Space>
                <ThunderboltOutlined />
                {t('pages.home.stack.title')}
              </Space>
            }
          >
            <Space size={[8, 8]} wrap>
              {STACKS.map((stack) => (
                <Tag key={stack} color="geekblue">
                  {stack}
                </Tag>
              ))}
            </Space>
            <Typography.Paragraph type="secondary" className={styles.stackDesc}>
              {t('pages.home.stack.description')}
            </Typography.Paragraph>
          </Card>
        </Col>
      </Row>

      <div className={styles.section}>
        <ModuleGrid />
      </div>
    </PageContainer>
  );
}
