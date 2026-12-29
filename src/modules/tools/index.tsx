import { PagePlaceholder } from '@/components/page-placeholder';
import { useTranslation } from '@/locales';
import type { ReactElement } from 'react';

export default function ToolsPage(): ReactElement {
  const t = useTranslation();
  return <PagePlaceholder title={t('pages.tools.title')} subTitle={t('pages.tools.subTitle')} />;
}
