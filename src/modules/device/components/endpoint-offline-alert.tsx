import { useTranslation } from '@/locales';
import { Alert } from 'antd';
import type { ReactElement } from 'react';

interface EndpointOfflineAlertProps {
  className?: string;
}

export function EndpointOfflineAlert({ className }: EndpointOfflineAlertProps): ReactElement {
  const t = useTranslation();
  return (
    <Alert
      className={className}
      type="info"
      showIcon
      title={t('pages.endpoint.offline.title')}
      description={t('pages.endpoint.offline.description')}
    />
  );
}
