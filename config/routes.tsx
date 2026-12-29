import {
  BarChartOutlined,
  DashboardOutlined,
  SendOutlined,
  SettingOutlined,
  ToolOutlined,
} from '@ant-design/icons';
import React from 'react';
import type { ReactNode } from 'react';

export interface AppRoute {
  path?: string;
  component?: string;
  redirect?: string;
  name?: string;
  icon?: ReactNode;
  hideInMenu?: boolean;
  routes?: AppRoute[];
}

const routes: AppRoute[] = [
  {
    path: '/',
    component: '@/layouts/basic-layout',
    routes: [
      { path: '/', redirect: '/overview' },
      {
        path: '/overview',
        name: 'menu.overview',
        icon: <DashboardOutlined />,
        component: '@/modules/overview',
      },
      {
        path: '/config',
        name: 'menu.config',
        icon: <SettingOutlined />,
        component: '@/modules/config',
      },
      {
        path: '/requests',
        name: 'menu.requests',
        icon: <SendOutlined />,
        component: '@/modules/requests',
      },
      {
        path: '/traffic',
        name: 'menu.traffic',
        icon: <BarChartOutlined />,
        component: '@/modules/traffic',
      },
      {
        path: '/tools',
        name: 'menu.tools',
        icon: <ToolOutlined />,
        component: '@/modules/tools',
      },
      { path: '*', redirect: '/overview' },
    ],
  },
];

export default routes;
