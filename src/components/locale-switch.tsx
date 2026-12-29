import { LOCALE } from '@/constant';
import { setLocale, useLocale, useTranslation } from '@/locales';
import { GlobalOutlined } from '@ant-design/icons';
import { Button, Tooltip } from 'antd';
import type { ReactElement } from 'react';

export function LocaleSwitch(): ReactElement {
  const t = useTranslation();
  const locale = useLocale();
  const nextLocale = locale === LOCALE.ZH_CN ? LOCALE.EN_US : LOCALE.ZH_CN;

  return (
    <Tooltip title={t('app.language.switch')}>
      <Button
        type="text"
        shape="circle"
        icon={<GlobalOutlined />}
        aria-label={t('app.language.switch')}
        onClick={() => setLocale(nextLocale)}
      />
    </Tooltip>
  );
}
