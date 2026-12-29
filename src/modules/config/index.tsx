import { PagePlaceholder } from '@/components/page-placeholder';
import { useTranslation } from '@/locales';
import type { ReactElement } from 'react';

export default function ConfigPage(): ReactElement {
  const t = useTranslation();
  return (
    <PagePlaceholder title={t('pages.config.title')} subTitle={t('pages.config.subTitle')} />
  );
}
