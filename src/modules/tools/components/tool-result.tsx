import { ContextMenu } from '@/components';
import { useTranslation } from '@/locales';
import {
  CheckOutlined,
  CloseOutlined,
  CopyOutlined,
  PlayCircleOutlined,
  ProfileOutlined,
} from '@ant-design/icons';
import { Alert, Button, Spin } from 'antd';
import type { MenuProps } from 'antd';
import { useMemo } from 'react';
import type { ReactElement, ReactNode } from 'react';

import { stringifyJson, type ToolResultView } from '../model';
import useStyles from '../style';
import { useCopyFeedback } from './copy-button';
import { JsonView } from './json-view';
import {
  CompressionView,
  KcpView,
  LatencyView,
  ProbeView,
  SelfCheckView,
  SelfTestView,
  SocketView,
  TagsView,
  ThroughputView,
  VersionsView,
  isCompressionReport,
  isKcpReport,
  isProbeReport,
  isRecord,
  isSocketReport,
  isThroughputReport,
  isVendorSelfCheck,
} from './result-views';

export type ToolRunStatus = 'idle' | 'loading' | 'success' | 'error';

interface ToolResultProps {
  status: ToolRunStatus;
  result: unknown;
  error: string | null;
  view?: ToolResultView;
  idleText?: string;
}

export function ToolResult({
  status,
  result,
  error,
  view = 'json',
  idleText,
}: ToolResultProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { state: copyState, copy } = useCopyFeedback();
  const success = status === 'success';
  const jsonText = useMemo(() => (success ? stringifyJson(result) : ''), [result, success]);

  const renderView = (): ReactNode => {
    switch (view) {
      case 'probe':
        return isProbeReport(result) ? <ProbeView report={result} /> : <JsonView value={result} />;
      case 'throughput':
        return isThroughputReport(result) ? (
          <ThroughputView report={result} />
        ) : (
          <JsonView value={result} />
        );
      case 'latency':
        return typeof result === 'number' ? (
          <LatencyView value={result} />
        ) : (
          <JsonView value={result} />
        );
      case 'versions':
        return isRecord(result) ? <VersionsView value={result} /> : <JsonView value={result} />;
      case 'self-check':
        return isVendorSelfCheck(result) ? (
          <SelfCheckView report={result} />
        ) : (
          <JsonView value={result} />
        );
      case 'self-test':
        return <SelfTestView value={result} />;
      case 'tags':
        return <TagsView value={result} />;
      case 'compression':
        return isCompressionReport(result) ? (
          <CompressionView report={result} />
        ) : (
          <JsonView value={result} />
        );
      case 'socket':
        return isSocketReport(result) ? (
          <SocketView report={result} />
        ) : (
          <JsonView value={result} />
        );
      case 'kcp':
        return isKcpReport(result) ? <KcpView report={result} /> : <JsonView value={result} />;
      case 'value':
        if (result === null || result === undefined || result === '') {
          return <span className={styles.emptyText}>{t('pages.tools.result.none')}</span>;
        }
        return (
          <span className={styles.scalarValue}>
            {typeof result === 'string' ? result : stringifyJson(result)}
          </span>
        );
      case 'json':
      default:
        return <JsonView value={result} />;
    }
  };

  const menuItems: MenuProps['items'] = [
    { key: 'copy', icon: <CopyOutlined />, label: t('pages.tools.copyResult') },
  ];
  const copyLabel =
    copyState === 'copied'
      ? t('pages.tools.copied')
      : copyState === 'failed'
        ? t('pages.tools.copyFailed')
        : t('pages.tools.copyJson');
  const copyIcon =
    copyState === 'copied' ? (
      <CheckOutlined />
    ) : copyState === 'failed' ? (
      <CloseOutlined />
    ) : (
      <CopyOutlined />
    );

  return (
    <ContextMenu items={success ? menuItems : undefined} onClick={() => copy(jsonText)}>
      <div className={styles.resultPanel}>
        <div className={styles.resultHeader}>
          <span className={styles.resultTitle}>
            <ProfileOutlined />
            {t('pages.tools.result.title')}
          </span>
          {success && (
            <div className={styles.resultActions}>
              <Button
                size="small"
                type="text"
                icon={copyIcon}
                aria-label={t('pages.tools.copyJson')}
                onClick={() => copy(jsonText)}
              >
                {copyLabel}
              </Button>
            </div>
          )}
        </div>

        {status === 'idle' && (
          <div className={styles.resultIdle}>
            <PlayCircleOutlined />
            <span>{idleText ?? t('pages.tools.result.empty')}</span>
          </div>
        )}
        {status === 'loading' && (
          <div className={styles.resultLoading}>
            <Spin size="small" />
            <span>{t('pages.tools.result.loading')}</span>
          </div>
        )}
        {status === 'error' && (
          <Alert
            type="error"
            showIcon
            title={t('pages.tools.result.failed')}
            description={error ?? undefined}
          />
        )}
        {success && <div className={styles.resultBody}>{renderView()}</div>}
      </div>
    </ContextMenu>
  );
}
