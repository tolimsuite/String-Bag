import { PageTransition } from '@/components';
import { LocaleSwitch } from '@/components/locale-switch';
import { useTranslation } from '@/locales';
import { getSystemBranding } from '@/system-config';
import { ProLayout } from '@ant-design/pro-components';
import { Outlet, history, useLocation } from '@umijs/max';
import { useMemo } from 'react';
import type { ReactElement } from 'react';

import { buildMenuData } from './menu';
import useStyles from './style';

export default function BasicLayout(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { pathname } = useLocation();
  const { name, logo } = getSystemBranding();
  const menuData = useMemo(() => buildMenuData(t), [t]);

  return (
    <ProLayout
      className={styles.layout}
      layout="side"
      navTheme="light"
      title={name}
      logo={logo}
      siderWidth={220}
      fixSiderbar
      fixedHeader
      location={{ pathname }}
      route={{ routes: menuData }}
      menu={{ locale: false }}
      footerRender={false}
      actionsRender={() => [<LocaleSwitch key="locale" />]}
      onMenuHeaderClick={() => history.push('/overview')}
      menuItemRender={(item, dom) => (
        <a
          href={item.path}
          onClick={(event) => {
            event.preventDefault();
            if (item.path) {
              history.push(item.path);
            }
          }}
        >
          {dom}
        </a>
      )}
    >
      <PageTransition transitionKey={pathname}>
        <Outlet />
      </PageTransition>
    </ProLayout>
  );
}
