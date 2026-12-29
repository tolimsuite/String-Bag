import { defineConfig } from '@umijs/max';

import routes from './routes';

export default defineConfig({
  title: 'String-Bag',
  favicons: ['/tauri.svg'],
  antd: {
    configProvider: {},
    appConfig: {},
  },
  routes,
  utoopack: {},
});
