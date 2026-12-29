import type { MessageKey } from '@/locales';
import type { MenuDataItem } from '@ant-design/pro-components';

import routes, { type AppRoute } from '../../config/routes';

function findLayoutRoutes(items: AppRoute[]): AppRoute[] {
  const layout = items.find((item) => item.component?.includes('basic-layout'));
  return layout?.routes ?? [];
}

export function buildMenuData(translate: (key: MessageKey) => string): MenuDataItem[] {
  const convert = (nodes: AppRoute[]): MenuDataItem[] =>
    nodes
      .filter((node) => node.path && !node.redirect && !node.hideInMenu && node.name)
      .map((node) => ({
        path: node.path,
        name: translate(node.name as MessageKey),
        icon: node.icon,
        children: node.routes ? convert(node.routes) : undefined,
      }));
  return convert(findLayoutRoutes(routes));
}
