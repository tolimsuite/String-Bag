import { useTranslation } from '@/locales';
import { PageContainer } from '@ant-design/pro-components';
import { Card, Empty } from 'antd';
import type { ReactElement } from 'react';

interface PagePlaceholderProps {
  title: string;
  subTitle: string;
}

export function PagePlaceholder({ title, subTitle }: PagePlaceholderProps): ReactElement {
  const t = useTranslation();
  return (
    <PageContainer title={title} subTitle={subTitle}>
      <Card variant="borderless">
        <Empty description={t('pages.placeholder.description')} />
      </Card>
    </PageContainer>
  );
}
