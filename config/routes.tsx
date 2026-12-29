import { HomeOutlined } from '@ant-design/icons';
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
      { path: '/', redirect: '/home' },
      {
        path: '/home',
        name: 'menu.home',
        icon: <HomeOutlined />,
        component: '@/modules/home',
      },
      { path: '*', redirect: '/home' },
    ],
  },
];

export default routes;
