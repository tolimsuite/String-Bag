import { useTranslation } from '@/locales';
import type { RuntimeAntdConfig } from '@umijs/max';
import { Result, theme } from 'antd';
import { Component } from 'react';
import type { ReactNode } from 'react';

import '@/styles/global.css';

export const antd: RuntimeAntdConfig = (memo) => {
  memo.theme = {
    algorithm: theme.defaultAlgorithm,
    token: {
      colorPrimary: '#1677ff',
      borderRadius: 8,
      fontFamily:
        "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'PingFang SC', 'Hiragino Sans GB', 'Microsoft YaHei', Roboto, 'Helvetica Neue', Arial, sans-serif",
    },
  };
  return memo;
};

function GeneralErrorPage(): ReactNode {
  const t = useTranslation();
  return (
    <Result
      status="error"
      title={t('error.generalTitle')}
      subTitle={t('error.generalDescription')}
    />
  );
}

class ErrorBoundary extends Component<Readonly<{ children: ReactNode }>, { failed: boolean }> {
  state = { failed: false };

  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

  render(): ReactNode {
    return this.state.failed ? <GeneralErrorPage /> : this.props.children;
  }
}

export function rootContainer(container: ReactNode) {
  return <ErrorBoundary>{container}</ErrorBoundary>;
}
