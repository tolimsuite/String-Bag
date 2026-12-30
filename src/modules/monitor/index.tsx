import {
  EmptyState,
  PageHeader,
  PillTabs,
  Reveal,
  SurfaceCard,
  type PillTabOption,
} from '@/components';
import { useTranslation } from '@/locales';
import type { MessageKey } from '@/locales';
import { EndpointOfflineAlert } from '@/modules/device/components/endpoint-offline-alert';
import { EventKindTag, SeverityTag } from '@/modules/device/components/event-tags';
import {
  useEndpointEvents,
  useEndpointStatus,
} from '@/modules/device/hooks/use-endpoint';
import {
  detailDurationSecs,
  detailRemoteEndpoint,
  eventSourceKind,
  extractProcessRows,
  formatDetailValue,
  formatEventDetails,
  formatTimestamp,
  sortEventsNewestFirst,
  type EndpointEvent,
  type EndpointPolicy,
  type EventSourceKind,
} from '@/modules/device/shared';
import { isTauriRuntime } from '@/requests';
import {
  FileSearchOutlined,
  SafetyCertificateOutlined,
} from '@ant-design/icons';
import { Alert, Table, Tag } from 'antd';
import type { TableProps } from 'antd';
import { useMemo, useState } from 'react';
import type { ReactElement, ReactNode } from 'react';

import useStyles from './style';

type MonitorTab = 'all' | 'apps' | 'process' | 'network';

const TAB_PREDICATES: Record<MonitorTab, (event: EndpointEvent) => boolean> = {
  all: () => true,
  apps: (event) => event.kind === 'activity' || event.kind === 'communication',
  process: (event) => event.kind === 'process',
  network: (event) => event.kind === 'network',
};

const PROCESS_COLUMN_KEYS: Record<string, MessageKey> = {
  pid: 'pages.endpoint.monitor.process.col.pid',
  processId: 'pages.endpoint.monitor.process.col.pid',
  process_id: 'pages.endpoint.monitor.process.col.pid',
  name: 'pages.endpoint.monitor.process.col.name',
  processName: 'pages.endpoint.monitor.process.col.name',
  process_name: 'pages.endpoint.monitor.process.col.name',
  command: 'pages.endpoint.monitor.process.col.name',
  cpu: 'pages.endpoint.monitor.process.col.cpu',
  cpuPercent: 'pages.endpoint.monitor.process.col.cpu',
  cpu_percent: 'pages.endpoint.monitor.process.col.cpu',
  cpuUsage: 'pages.endpoint.monitor.process.col.cpu',
  cpu_usage: 'pages.endpoint.monitor.process.col.cpu',
  memory: 'pages.endpoint.monitor.process.col.memory',
  memoryPercent: 'pages.endpoint.monitor.process.col.memory',
  memory_percent: 'pages.endpoint.monitor.process.col.memory',
  memoryMb: 'pages.endpoint.monitor.process.col.memory',
  memory_mb: 'pages.endpoint.monitor.process.col.memory',
  memoryKb: 'pages.endpoint.monitor.process.col.memory',
  memory_kb: 'pages.endpoint.monitor.process.col.memory',
  rss: 'pages.endpoint.monitor.process.col.memory',
  rssMb: 'pages.endpoint.monitor.process.col.memory',
  rss_mb: 'pages.endpoint.monitor.process.col.memory',
  memoryBytes: 'pages.endpoint.monitor.process.col.memory',
  user: 'pages.endpoint.monitor.process.col.user',
};

function processColumnTitle(
  key: string,
  t: ReturnType<typeof useTranslation>,
): string {
  const messageKey = PROCESS_COLUMN_KEYS[key];
  return messageKey ? t(messageKey) : key;
}

function buildProcessColumns(
  rows: Record<string, unknown>[],
  t: ReturnType<typeof useTranslation>,
): TableProps<Record<string, unknown>>['columns'] {
  const keys: string[] = [];
  for (const row of rows) {
    for (const key of Object.keys(row)) {
      if (!keys.includes(key)) {
        keys.push(key);
      }
    }
  }
  return keys.map((key) => ({
    title: processColumnTitle(key, t),
    dataIndex: key,
    key,
    render: (value: unknown) => formatDetailValue(value),
  }));
}

function EventField({
  label,
  value,
}: {
  label: string;
  value: string;
}): ReactElement {
  const { styles } = useStyles();
  return (
    <span className={styles.eventField}>
      <span className={styles.eventFieldLabel}>{label}</span>
      <span>{value}</span>
    </span>
  );
}

const EVENT_SOURCE_KEYS: Record<EventSourceKind, MessageKey> = {
  browserHistory: 'pages.endpoint.source.browserHistory',
  systemConnection: 'pages.endpoint.source.systemConnection',
  browserWindow: 'pages.endpoint.source.browserWindow',
  engine: 'pages.endpoint.source.engine',
  other: 'pages.endpoint.source.other',
};

function EventFields({ event }: { event: EndpointEvent }): ReactElement | null {
  const t = useTranslation();
  const { styles } = useStyles();
  const fields: { key: string; label: string; value: string }[] = [];
  const source = eventSourceKind(event.details);
  if (source) {
    fields.push({
      key: 'source',
      label: t('pages.endpoint.event.source'),
      value: t(EVENT_SOURCE_KEYS[source]),
    });
  }
  const durationSecs = detailDurationSecs(event.details);
  if (durationSecs !== null) {
    fields.push({
      key: 'duration',
      label: t('pages.endpoint.event.duration'),
      value: t('pages.endpoint.event.durationValue', { value: durationSecs }),
    });
  }
  const remoteEndpoint = detailRemoteEndpoint(event.details);
  if (remoteEndpoint) {
    fields.push({
      key: 'remote',
      label: t('pages.endpoint.event.remote'),
      value: remoteEndpoint,
    });
  }
  if (event.appName) {
    fields.push({ key: 'app', label: t('pages.endpoint.event.app'), value: event.appName });
  }
  if (event.windowTitle) {
    fields.push({
      key: 'window',
      label: t('pages.endpoint.event.window'),
      value: event.windowTitle,
    });
  }
  if (event.url) {
    fields.push({ key: 'url', label: t('pages.endpoint.event.url'), value: event.url });
  }
  if (event.domain) {
    fields.push({
      key: 'domain',
      label: t('pages.endpoint.event.domain'),
      value: event.domain,
    });
  }
  if (event.filePath) {
    fields.push({ key: 'file', label: t('pages.endpoint.event.file'), value: event.filePath });
  }
  if (event.processName) {
    fields.push({
      key: 'process',
      label: t('pages.endpoint.event.process'),
      value: event.processName,
    });
  }
  if (event.pid !== null) {
    fields.push({
      key: 'pid',
      label: t('pages.endpoint.event.pid'),
      value: String(event.pid),
    });
  }
  if (fields.length === 0) {
    return null;
  }
  return (
    <div className={styles.eventFields}>
      {fields.map((field) => (
        <EventField key={field.key} label={field.label} value={field.value} />
      ))}
    </div>
  );
}

function PolicyRow({
  label,
  enabled,
}: {
  label: string;
  enabled: boolean;
}): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  return (
    <div className={styles.policyRow}>
      <span>{label}</span>
      <Tag
        className={styles.policyTag}
        color={enabled ? 'success' : 'default'}
      >
        {t(enabled ? 'pages.endpoint.state.enabled' : 'pages.endpoint.state.disabled')}
      </Tag>
    </div>
  );
}

function PolicySummary({ policy }: { policy: EndpointPolicy }): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  return (
    <div className={styles.policyList}>
      <PolicyRow
        label={t('pages.endpoint.monitor.policy.recording')}
        enabled={policy.captureEnabled && policy.screenRecordingEnabled}
      />
      <PolicyRow
        label={t('pages.endpoint.monitor.policy.process')}
        enabled={policy.captureEnabled && policy.processTrackingEnabled}
      />
      <PolicyRow
        label={t('pages.endpoint.monitor.policy.communication')}
        enabled={policy.captureEnabled && policy.communicationTrackingEnabled}
      />
      <PolicyRow
        label={t('pages.endpoint.monitor.policy.internet')}
        enabled={policy.captureEnabled && policy.internetTrackingEnabled}
      />
      <p className={styles.hint}>
        {t('pages.endpoint.monitor.policy.interval', {
          activity: policy.activityIntervalSecs,
          recording: policy.recordingFrameIntervalSecs,
        })}
      </p>
      <p className={styles.hint}>
        {t('pages.endpoint.monitor.policy.recordingNote')}
      </p>
    </div>
  );
}

function CardTitle({
  icon,
  title,
  meta,
}: {
  icon: ReactNode;
  title: string;
  meta?: ReactNode;
}): ReactElement {
  const { styles } = useStyles();
  return (
    <div className={styles.cardTitleRow}>
      <span className={styles.cardTitle}>
        <span className={styles.titleIcon}>{icon}</span>
        {title}
      </span>
      {meta}
    </div>
  );
}

export default function MonitorPage(): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const tauri = isTauriRuntime();
  const { status, loading, error } = useEndpointStatus();
  const {
    events,
    loading: eventsLoading,
    error: eventsError,
  } = useEndpointEvents(200, 2500);
  const [tab, setTab] = useState<MonitorTab>('all');

  const sortedEvents = useMemo(() => sortEventsNewestFirst(events), [events]);
  const filteredEvents = useMemo(
    () => sortedEvents.filter(TAB_PREDICATES[tab]),
    [sortedEvents, tab],
  );

  const tabOptions: PillTabOption<MonitorTab>[] = [
    { key: 'all', label: t('pages.endpoint.monitor.events.tab.all') },
    { key: 'apps', label: t('pages.endpoint.monitor.events.tab.apps') },
    { key: 'process', label: t('pages.endpoint.monitor.events.tab.process') },
    { key: 'network', label: t('pages.endpoint.monitor.events.tab.network') },
  ];

  const header = (
    <Reveal>
      <div className={styles.headerBlock}>
        <PageHeader title={t('pages.endpoint.monitor.title')}>
          {status && (
            <span className={styles.headerTags}>
              <span
                className={cx(
                  styles.statusPill,
                  status.recording ? styles.statusPillOn : styles.statusPillOff,
                )}
              >
                <span className={styles.statusDot} />
                {t(
                  status.recording
                    ? 'pages.endpoint.state.recording'
                    : 'pages.endpoint.state.notRecording',
                )}
              </span>
              {status.deviceCode && <Tag>{status.deviceCode}</Tag>}
            </span>
          )}
        </PageHeader>
        <p className={styles.subtitle}>{t('pages.endpoint.monitor.subtitle')}</p>
      </div>
    </Reveal>
  );

  if (!tauri) {
    return (
      <div className={styles.page}>
        {header}
        <Reveal delay={0.04}>
          <EndpointOfflineAlert />
        </Reveal>
        <Reveal delay={0.08}>
          <SurfaceCard>
            <EmptyState description={t('pages.endpoint.unavailable')} />
          </SurfaceCard>
        </Reveal>
      </div>
    );
  }

  if (!status) {
    return (
      <div className={styles.page}>
        {header}
        {error && (
          <Reveal delay={0.04}>
            <Alert type="error" showIcon title={error} />
          </Reveal>
        )}
        <Reveal delay={0.08}>
          <SurfaceCard>
            <EmptyState
              description={
                loading
                  ? t('pages.endpoint.loading')
                  : t('pages.endpoint.unavailable')
              }
            />
          </SurfaceCard>
        </Reveal>
      </div>
    );
  }

  return (
    <div className={styles.page}>
      {header}

      {error && (
        <Reveal delay={0.03}>
          <Alert type="warning" showIcon title={error} />
        </Reveal>
      )}

      <Reveal delay={0.04}>
        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<SafetyCertificateOutlined />}
            title={t('pages.endpoint.monitor.policy.title')}
          />
          <p className={styles.hint}>{t('pages.endpoint.monitor.policy.desc')}</p>
          <PolicySummary policy={status.policy} />
        </SurfaceCard>
      </Reveal>

      <Reveal delay={0.08}>
        <SurfaceCard className={styles.card}>
          <div className={styles.eventHeader}>
            <CardTitle
              icon={<FileSearchOutlined />}
              title={t('pages.endpoint.monitor.events.title')}
              meta={t('pages.endpoint.monitor.events.count', {
                count: filteredEvents.length,
              })}
            />
            <PillTabs
              options={tabOptions}
              value={tab}
              onChange={setTab}
              ariaLabel={t('pages.endpoint.monitor.events.title')}
              size="small"
            />
          </div>
          {eventsError && <Alert type="warning" showIcon title={eventsError} />}
          {filteredEvents.length === 0 ? (
            <EmptyState
              description={
                eventsLoading
                  ? t('pages.endpoint.loading')
                  : t('pages.endpoint.monitor.events.empty')
              }
            />
          ) : (
            <ul className={styles.eventList}>
              {filteredEvents.map((event) => {
                const processRows =
                  event.kind === 'process' ? extractProcessRows(event.details) : [];
                const detailsText =
                  event.kind === 'process' ? '' : formatEventDetails(event.details);
                return (
                  <li key={event.eventId} className={styles.eventItem}>
                    <div className={styles.eventTop}>
                      <span className={styles.eventTags}>
                        <EventKindTag kind={event.kind} />
                        <SeverityTag severity={event.severity} />
                        {event.appName && <Tag>{event.appName}</Tag>}
                      </span>
                      <span className={styles.eventTime}>
                        {formatTimestamp(event.occurredAt)}
                      </span>
                    </div>
                    <span className={styles.eventSummary}>{event.summary}</span>
                    <EventFields event={event} />
                    {event.kind === 'process' && (
                      <div className={styles.processPanel}>
                        {processRows.length > 0 ? (
                          <>
                            <span className={styles.processTitle}>
                              {t('pages.endpoint.monitor.process.title')}
                            </span>
                            <Table
                              size="small"
                              pagination={false}
                              rowKey="__processKey"
                              dataSource={processRows.map((row, index) => ({
                                ...row,
                                __processKey: `process-${index}`,
                              }))}
                              columns={buildProcessColumns(processRows, t)}
                              scroll={{ x: 'max-content' }}
                            />
                          </>
                        ) : (
                          <span className={styles.processEmpty}>
                            {t('pages.endpoint.monitor.process.empty')}
                          </span>
                        )}
                      </div>
                    )}
                    {detailsText && (
                      <details className={styles.detailsBlock}>
                        <summary>{t('pages.endpoint.event.details')}</summary>
                        <pre className={styles.detailsPre}>{detailsText}</pre>
                      </details>
                    )}
                  </li>
                );
              })}
            </ul>
          )}
        </SurfaceCard>
      </Reveal>
    </div>
  );
}
