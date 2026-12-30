import {
  BarChartOutlined,
  DashboardOutlined,
  MonitorOutlined,
  SafetyCertificateOutlined,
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
        component: '@/modules/device-overview',
      },
      {
        path: '/monitor',
        name: 'menu.monitor',
        icon: <MonitorOutlined />,
        component: '@/modules/monitor',
      },
      {
        path: '/security',
        name: 'menu.security',
        icon: <SafetyCertificateOutlined />,
        component: '@/modules/security',
      },
      {
        path: '/settings',
        name: 'menu.settings',
        icon: <SettingOutlined />,
        component: '@/modules/settings',
      },
      {
        path: '/config',
        name: 'menu.config',
        icon: <SettingOutlined />,
        hideInMenu: true,
        component: '@/modules/config',
      },
      {
        path: '/requests',
        name: 'menu.requests',
        icon: <SendOutlined />,
        hideInMenu: true,
        component: '@/modules/requests',
      },
      {
        path: '/traffic',
        name: 'menu.traffic',
        icon: <BarChartOutlined />,
        hideInMenu: true,
        component: '@/modules/traffic',
      },
      {
        path: '/tools',
        name: 'menu.tools',
        icon: <ToolOutlined />,
        hideInMenu: true,
        component: '@/modules/tools',
      },
      { path: '*', redirect: '/overview' },
    ],
  },
];

export default routes;
