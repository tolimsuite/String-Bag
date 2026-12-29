import { PagePlaceholder } from '@/components/page-placeholder';
import { useTranslation } from '@/locales';
import type { ReactElement } from 'react';

export default function TrafficPage(): ReactElement {
  const t = useTranslation();
  return (
    <PagePlaceholder title={t('pages.traffic.title')} subTitle={t('pages.traffic.subTitle')} />
  );
}
