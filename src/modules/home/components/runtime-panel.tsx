import { useTranslation } from '@/locales';
import { CloudServerOutlined, ReloadOutlined } from '@ant-design/icons';
import {
  Alert,
  Button,
  Card,
  Descriptions,
  Skeleton,
  Space,
  Tag,
  Typography,
} from 'antd';
import type { ReactElement } from 'react';

import type { RuntimeState } from '../model';

interface RuntimePanelProps {
  state: RuntimeState;
  onRefresh: () => void;
}

export function RuntimePanel({ state, onRefresh }: RuntimePanelProps): ReactElement {
  const t = useTranslation();

  return (
    <Card
      title={
        <Space>
          <CloudServerOutlined />
          {t('pages.home.runtime.title')}
        </Space>
      }
      extra={
        <Button
          size="small"
          icon={<ReloadOutlined />}
          loading={state.status === 'loading'}
          onClick={onRefresh}
        >
          {t('pages.home.runtime.refresh')}
        </Button>
      }
    >
      {state.status === 'loading' && <Skeleton active paragraph={{ rows: 4 }} />}

      {state.status === 'unavailable' && (
        <Alert
          type="warning"
          showIcon
          title={t('pages.home.runtime.unavailable.title')}
          description={state.message}
        />
      )}

      {state.status === 'ready' && (
        <Descriptions
          column={1}
          size="small"
          colon={false}
          styles={{ label: { width: 120 } }}
          items={[
            {
              key: 'version',
              label: t('pages.home.runtime.version'),
              children: <Tag color="blue">v{state.info.app_version}</Tag>,
            },
            {
              key: 'platform',
              label: t('pages.home.runtime.platform'),
              children: (
                <Space>
                  <span>{state.info.platform}</span>
                  {state.info.platform_supported ? (
                    <Tag color="success">{t('pages.home.runtime.supported')}</Tag>
                  ) : (
                    <Tag color="warning">{t('pages.home.runtime.unsupported')}</Tag>
                  )}
                </Space>
              ),
            },
            {
              key: 'vendor',
              label: t('pages.home.runtime.vendor'),
              children: (
                <Space orientation="vertical" size={4}>
                  <Typography.Text>
                    <Tag color="green">C</Tag>
                    nest · {state.info.vendor.nest}
                  </Typography.Text>
                  <Typography.Text>
                    <Tag color="blue">C++</Tag>
                    trochilus · {state.info.vendor.trochilus}
                  </Typography.Text>
                  <Typography.Text>
                    <Tag color="orange">Rust</Tag>
                    queen · {state.info.vendor.queen}
                  </Typography.Text>
                </Space>
              ),
            },
          ]}
        />
      )}
    </Card>
  );
}
