import {
  EmptyState,
  KeyValuePanel,
  PageHeader,
  Reveal,
  StatTile,
  SurfaceCard,
  type KeyValueItem,
} from '@/components';
import { useTranslation } from '@/locales';
import { EndpointOfflineAlert } from '@/modules/device/components/endpoint-offline-alert';
import { EventKindTag, SeverityTag } from '@/modules/device/components/event-tags';
import { useEndpointStatus } from '@/modules/device/hooks/use-endpoint';
import {
  EVENT_KINDS,
  countEventsByKind,
  endpointStart,
  endpointStop,
  endpointSyncNow,
  eventKindKey,
  formatTimestamp,
  phaseKey,
  sortEventsNewestFirst,
  type EndpointEvent,
  type EndpointStatus,
} from '@/modules/device/shared';
import { useOverview } from '@/modules/overview/hooks/use-overview';
import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import {
  BarChartOutlined,
  CloudServerOutlined,
  DesktopOutlined,
  LinkOutlined,
  PauseCircleOutlined,
  PlayCircleOutlined,
  ReloadOutlined,
  SafetyCertificateOutlined,
  SyncOutlined,
  ThunderboltOutlined,
  UserOutlined,
} from '@ant-design/icons';
import { Alert, App, Button, Tag } from 'antd';
import { useMemo, useState } from 'react';
import type { ReactElement, ReactNode } from 'react';

import useStyles from './style';

type QuickAction = 'start' | 'stop' | 'sync';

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
      {meta !== undefined && <span className={styles.cardMeta}>{meta}</span>}
    </div>
  );
}

function StatusPill({
  active,
  label,
}: {
  active: boolean;
  label: string;
}): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <span className={cx(styles.statusPill, active ? styles.statusPillOn : styles.statusPillOff)}>
      <span className={styles.statusDot} />
      {label}
    </span>
  );
}

function eventContext(event: EndpointEvent): string {
  return [event.appName, event.windowTitle, event.url ?? event.domain, event.filePath]
    .filter((value): value is string => Boolean(value))
    .join(' · ');
}

function buildBindingItems(
  status: EndpointStatus,
  t: ReturnType<typeof useTranslation>,
): KeyValueItem[] | null {
  if (status.binding.kind === 'employee' && status.binding.employee) {
    const employee = status.binding.employee;
    return [
      { label: t('pages.endpoint.overview.binding.name'), value: employee.name || '--' },
      {
        label: t('pages.endpoint.overview.binding.employeeNumber'),
        value: employee.employeeNumber || '--',
      },
      {
        label: t('pages.endpoint.overview.binding.department'),
        value: employee.department || '--',
      },
    ];
  }
  if (status.binding.kind === 'room' && status.binding.room) {
    const room = status.binding.room;
    return [
      {
        label: t('pages.endpoint.overview.binding.roomName'),
        value: room.displayName || '--',
      },
      { label: t('pages.endpoint.overview.binding.platform'), value: room.platform || '--' },
      {
        label: t('pages.endpoint.overview.binding.platformRoomId'),
        value: room.platformRoomId || '--',
      },
    ];
  }
  return null;
}

export default function DeviceOverviewPage(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { message } = App.useApp();
  const tauri = isTauriRuntime();
  const { status, loading, error, refresh, updateStatus } = useEndpointStatus();
  const overview = useOverview();
  const [action, setAction] = useState<QuickAction | null>(null);

  const events = useMemo(
    () => sortEventsNewestFirst(status?.recentEvents ?? []),
    [status],
  );
  const counts = useMemo(() => countEventsByKind(events), [events]);

  const runAction = async (kind: QuickAction) => {
    if (!tauri) {
      return;
    }
    setAction(kind);
    try {
      let next: EndpointStatus;
      if (kind === 'start') {
        next = await endpointStart();
      } else if (kind === 'stop') {
        next = await endpointStop();
      } else {
        next = await endpointSyncNow();
      }
      updateStatus(next);
      if (kind === 'start') {
        message.success(t('pages.endpoint.message.started'));
      } else if (kind === 'stop') {
        message.success(t('pages.endpoint.message.stopped'));
      } else {
        message.success(t('pages.endpoint.message.synced'));
      }
    } catch (cause) {
      message.error(
        t('pages.endpoint.message.actionFailed', { message: getErrorMessage(cause) }),
      );
    } finally {
      setAction(null);
    }
  };

  const headerTitle = status
    ? status.deviceName || status.deviceCode || t('pages.endpoint.overview.title')
    : t('pages.endpoint.overview.title');

  const header = (
    <Reveal>
      <div className={styles.headerBlock}>
        <PageHeader
          title={headerTitle}
          actions={
            <Button
              className={styles.refreshButton}
              icon={<ReloadOutlined />}
              loading={loading && !status}
              onClick={() => void refresh()}
            >
              {t('pages.endpoint.refresh')}
            </Button>
          }
        >
          {status && (
            <span className={styles.headerTags}>
              <StatusPill
                active={status.running}
                label={t(
                  status.running
                    ? 'pages.endpoint.state.running'
                    : 'pages.endpoint.state.stopped',
                )}
              />
              <StatusPill
                active={status.connected}
                label={t(
                  status.connected
                    ? 'pages.endpoint.state.connected'
                    : 'pages.endpoint.state.disconnected',
                )}
              />
              <StatusPill
                active={status.registered}
                label={t(
                  status.registered
                    ? 'pages.endpoint.state.registered'
                    : 'pages.endpoint.state.unregistered',
                )}
              />
              <Tag>{status.deviceCode || t('pages.endpoint.state.unregistered')}</Tag>
            </span>
          )}
        </PageHeader>
        <p className={styles.subtitle}>
          {t('pages.endpoint.overview.title')} · {t('pages.endpoint.overview.subtitle')}
        </p>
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
            <EmptyState description={t('pages.endpoint.loading')}>
              {!loading && (
                <Button onClick={() => void refresh()}>{t('pages.endpoint.retry')}</Button>
              )}
            </EmptyState>
          </SurfaceCard>
        </Reveal>
      </div>
    );
  }

  const bindingItems = buildBindingItems(status, t);
  const phase = phaseKey(status.statusPhase);
  const phaseLabel = phase ? t(phase) : status.statusPhase || '--';
  const identityItems: KeyValueItem[] = [
    {
      label: t('pages.endpoint.overview.identity.deviceCode'),
      value: status.deviceCode || t('pages.endpoint.state.unregistered'),
    },
    {
      label: t('pages.endpoint.overview.identity.deviceNumber'),
      value: status.deviceNumber || '--',
    },
    {
      label: t('pages.endpoint.overview.identity.deviceUid'),
      value: status.deviceUid,
      wrap: true,
    },
    {
      label: t('pages.endpoint.overview.identity.serverUrl'),
      value: status.serverUrl || '--',
      wrap: true,
    },
    {
      label: t('pages.endpoint.overview.identity.lastSync'),
      value: formatTimestamp(status.lastSyncAt),
    },
    {
      label: t('pages.endpoint.overview.identity.lastHeartbeat'),
      value: formatTimestamp(status.lastHeartbeatAt),
    },
    {
      label: t('pages.endpoint.overview.identity.lastError'),
      value: status.lastError || '--',
      tone: status.lastError ? 'danger' : 'default',
      wrap: true,
    },
  ];
  const realtimeItems: KeyValueItem[] = [
    {
      label: t('pages.endpoint.overview.realtime.currentApp'),
      value: status.currentApp || '--',
    },
    {
      label: t('pages.endpoint.overview.realtime.currentWindow'),
      value: status.currentWindowTitle || '--',
      wrap: true,
    },
    {
      label: t('pages.endpoint.overview.realtime.currentUrl'),
      value: status.currentUrl || '--',
      wrap: true,
    },
    {
      label: t('pages.endpoint.overview.realtime.phase'),
      value: phaseLabel,
    },
    {
      label: t('pages.endpoint.overview.realtime.recording'),
      value: status.recording
        ? `${t('pages.endpoint.state.recording')}${status.recordingId ? ` · ${status.recordingId}` : ''}`
        : t('pages.endpoint.state.notRecording'),
      tone: status.recording ? 'success' : 'default',
    },
    {
      label: t('pages.endpoint.overview.realtime.permissionScreen'),
      value: status.permissions.screen || '--',
    },
    {
      label: t('pages.endpoint.overview.realtime.permissionClipboard'),
      value: status.permissions.clipboard || '--',
    },
    {
      label: t('pages.endpoint.overview.realtime.permissionAccessibility'),
      value: status.permissions.accessibility || '--',
    },
    {
      label: t('pages.endpoint.overview.realtime.permissionBrowserHistory'),
      value: status.permissions.browserHistory || '--',
    },
  ];

  const acceleration = overview.snapshot?.acceleration ?? null;
  const accelerationActive = acceleration?.active === true;
  const benchmark = acceleration?.optimization.benchmark ?? null;
  const speedupPercent =
    benchmark && benchmark.speedup_percent > 0 ? benchmark.speedup_percent : null;
  const pendingAuth = acceleration
    ? acceleration.pending_authorization || acceleration.failed > 0
    : false;

  return (
    <div className={styles.page}>
      {header}

      {error && (
        <Reveal delay={0.03}>
          <Alert type="warning" showIcon title={error} />
        </Reveal>
      )}
      {status.lastError && (
        <Reveal delay={0.03}>
          <Alert
            type="warning"
            showIcon
            title={t('pages.endpoint.overview.lastErrorTitle')}
            description={status.lastError}
          />
        </Reveal>
      )}
      {status.lastRemoteMessage && (
        <Reveal delay={0.035}>
          <Alert
            type="info"
            showIcon
            title={t('pages.endpoint.overview.remoteMessageTitle', {
              time: formatTimestamp(status.lastRemoteMessage.receivedAt),
            })}
            description={status.lastRemoteMessage.text}
          />
        </Reveal>
      )}

      <Reveal className={styles.topRow} delay={0.04}>
        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<SafetyCertificateOutlined />}
            title={t('pages.endpoint.overview.actions.title')}
          />
          <div className={styles.actionRow}>
            {status.running ? (
              <Button
                icon={<PauseCircleOutlined />}
                loading={action === 'stop'}
                disabled={action !== null}
                onClick={() => void runAction('stop')}
              >
                {t('pages.endpoint.action.stop')}
              </Button>
            ) : (
              <Button
                type="primary"
                icon={<PlayCircleOutlined />}
                loading={action === 'start'}
                disabled={action !== null}
                onClick={() => void runAction('start')}
              >
                {t('pages.endpoint.action.start')}
              </Button>
            )}
            <Button
              icon={<SyncOutlined spin={action === 'sync'} />}
              loading={action === 'sync'}
              disabled={action !== null}
              onClick={() => void runAction('sync')}
            >
              {action === 'sync'
                ? t('pages.endpoint.action.syncing')
                : t('pages.endpoint.action.sync')}
            </Button>
          </div>
          <p className={styles.hint}>{t('pages.endpoint.overview.actions.hint')}</p>
          <p className={styles.backgroundLine}>
            {t('pages.endpoint.overview.actions.background', {
              auto: t(
                status.autoLaunch
                  ? 'pages.endpoint.state.enabled'
                  : 'pages.endpoint.state.disabled',
              ),
              silent: t(
                status.silentStart
                  ? 'pages.endpoint.state.enabled'
                  : 'pages.endpoint.state.disabled',
              ),
              background: t(
                status.backgroundMode
                  ? 'pages.endpoint.state.enabled'
                  : 'pages.endpoint.state.disabled',
              ),
            })}
          </p>
        </SurfaceCard>

        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<ThunderboltOutlined />}
            title={t('pages.endpoint.overview.card.acceleration')}
            meta={
              <StatusPill
                active={accelerationActive}
                label={t(
                  accelerationActive
                    ? 'pages.endpoint.state.running'
                    : 'pages.endpoint.state.stopped',
                )}
              />
            }
          />
          <div className={styles.accelerationValueRow}>
            {speedupPercent !== null && (
              <span className={styles.speedupBadge}>
                <ThunderboltOutlined />
                {t('pages.endpoint.overview.acceleration.speedup', {
                  value: speedupPercent.toFixed(0),
                })}
              </span>
            )}
            {acceleration?.optimization.strategy && (
              <span className={styles.cardMeta}>
                {t('pages.endpoint.overview.acceleration.profile', {
                  profile: acceleration.optimization.strategy,
                })}
              </span>
            )}
          </div>
          {benchmark && (
            <p className={styles.hint}>
              {t('pages.endpoint.overview.acceleration.benchmark', {
                baseline: benchmark.baseline_ms.toFixed(1),
                accelerated: benchmark.accelerated_ms.toFixed(1),
              })}
            </p>
          )}
          <p className={styles.hint}>{t('pages.endpoint.overview.acceleration.desc')}</p>
          {pendingAuth && acceleration && (
            <div className={styles.authRow}>
              <span>
                {t('pages.overview.status.authPending', {
                  count: acceleration.failed + acceleration.unsupported,
                })}
              </span>
              <Button
                size="small"
                loading={overview.elevating}
                onClick={() => void overview.elevateAcceleration()}
              >
                {t('pages.overview.status.authorizeNow')}
              </Button>
            </div>
          )}
          <div className={styles.actionRow}>
            <Button
              type={accelerationActive ? 'default' : 'primary'}
              icon={<ThunderboltOutlined />}
              loading={overview.toggling}
              disabled={!overview.connected || overview.toggling}
              onClick={() => void overview.toggleAcceleration()}
            >
              {t(
                accelerationActive
                  ? 'pages.endpoint.overview.acceleration.stop'
                  : 'pages.endpoint.overview.acceleration.start',
              )}
            </Button>
          </div>
        </SurfaceCard>
      </Reveal>

      <Reveal className={styles.gridTwo} delay={0.06}>
        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<CloudServerOutlined />}
            title={t('pages.endpoint.overview.card.identity')}
          />
          <KeyValuePanel items={identityItems} />
        </SurfaceCard>

        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<UserOutlined />}
            title={t('pages.endpoint.overview.card.binding')}
          />
          {bindingItems ? (
            <KeyValuePanel items={bindingItems} />
          ) : (
            <div className={styles.bindingUnbound}>
              <Tag>{t('pages.endpoint.overview.binding.unbound')}</Tag>
              <p className={styles.bindingHint}>
                {t('pages.endpoint.overview.binding.unboundHint')}
              </p>
            </div>
          )}
        </SurfaceCard>

        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<DesktopOutlined />}
            title={t('pages.endpoint.overview.card.realtime')}
          />
          <KeyValuePanel items={realtimeItems} />
        </SurfaceCard>

        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<BarChartOutlined />}
            title={t('pages.endpoint.overview.card.stats')}
          />
          <div className={styles.statsGrid}>
            <StatTile
              label={t('pages.endpoint.overview.stats.eventsSent')}
              value={status.eventsSent}
            />
            <StatTile
              label={t('pages.endpoint.overview.stats.eventsQueued')}
              value={status.eventsQueued}
            />
            <StatTile
              label={t('pages.endpoint.overview.stats.spoolPending')}
              value={status.spoolPending}
            />
            <StatTile
              label={t('pages.endpoint.overview.stats.screenshotsSent')}
              value={status.screenshotsSent}
            />
            <StatTile
              label={t('pages.endpoint.overview.stats.dlpAlerts')}
              value={counts.dlp}
              tone={counts.dlp > 0 ? 'danger' : 'default'}
            />
          </div>
          <div className={styles.kindSection}>
            <span className={styles.kindTitle}>
              {t('pages.endpoint.overview.stats.kindCounts')}
            </span>
            <div className={styles.kindChips}>
              {EVENT_KINDS.map((kind) => (
                <span key={kind} className={styles.kindChip}>
                  {t(eventKindKey(kind))}
                  <span className={styles.kindChipCount}>{counts[kind]}</span>
                </span>
              ))}
            </div>
          </div>
        </SurfaceCard>
      </Reveal>

      <Reveal delay={0.08}>
        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<LinkOutlined />}
            title={t('pages.endpoint.overview.card.events')}
            meta={t('pages.endpoint.overview.events.showing', { count: events.length })}
          />
          {events.length === 0 ? (
            <EmptyState description={t('pages.endpoint.overview.events.empty')} />
          ) : (
            <ul className={styles.eventList}>
              {events.slice(0, 12).map((event) => {
                const context = eventContext(event);
                return (
                  <li key={event.eventId} className={styles.eventItem}>
                    <div className={styles.eventTop}>
                      <span className={styles.eventTags}>
                        <EventKindTag kind={event.kind} />
                        <SeverityTag severity={event.severity} />
                      </span>
                      <span className={styles.eventTime}>
                        {formatTimestamp(event.occurredAt)}
                      </span>
                    </div>
                    <span className={styles.eventSummary}>{event.summary}</span>
                    {context && <span className={styles.eventContext}>{context}</span>}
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
