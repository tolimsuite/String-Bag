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
import {
  useEndpointEvents,
  useEndpointStatus,
} from '@/modules/device/hooks/use-endpoint';
import {
  countEventsByKind,
  endpointConfig,
  endpointSaveConfig,
  formatEventDetails,
  formatPolicyList,
  formatTimestamp,
  isDlpEvent,
  parsePolicyList,
  sortEventsNewestFirst,
  type EndpointConfig,
  type EndpointEvent,
  type EndpointPolicy,
} from '@/modules/device/shared';
import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import {
  FileProtectOutlined,
  ReloadOutlined,
  SafetyCertificateOutlined,
  SaveOutlined,
  WarningOutlined,
} from '@ant-design/icons';
import { Alert, App, Button, Input, Switch, Tag } from 'antd';
import { useCallback, useEffect, useMemo, useState } from 'react';
import type { ReactElement } from 'react';

import useStyles from './style';

interface DlpFormState {
  dlpEnabled: boolean;
  clipboardDlpEnabled: boolean;
  blockSensitiveClipboard: boolean;
  sensitiveKeywords: string;
  sensitiveExtensions: string;
  watchedDirectories: string;
}

function formFromPolicy(policy: EndpointPolicy): DlpFormState {
  return {
    dlpEnabled: policy.dlpEnabled,
    clipboardDlpEnabled: policy.clipboardDlpEnabled,
    blockSensitiveClipboard: policy.blockSensitiveClipboard,
    sensitiveKeywords: formatPolicyList(policy.sensitiveKeywords),
    sensitiveExtensions: formatPolicyList(policy.sensitiveExtensions),
    watchedDirectories: formatPolicyList(policy.watchedDirectories),
  };
}

function AlertFields({ event }: { event: EndpointEvent }): ReactElement | null {
  const t = useTranslation();
  const { styles } = useStyles();
  const fields: { key: string; label: string; value: string }[] = [];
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
  if (fields.length === 0) {
    return null;
  }
  return (
    <div className={styles.alertFields}>
      {fields.map((field) => (
        <span key={field.key}>
          {field.label}: {field.value}
        </span>
      ))}
    </div>
  );
}

export default function SecurityPage(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { message } = App.useApp();
  const tauri = isTauriRuntime();
  const { status, loading, error, updateStatus } = useEndpointStatus();
  const { events, loading: eventsLoading, error: eventsError } = useEndpointEvents(200, 2500);
  const [config, setConfig] = useState<EndpointConfig | null>(null);
  const [form, setForm] = useState<DlpFormState | null>(null);
  const [configLoading, setConfigLoading] = useState(() => tauri);
  const [configError, setConfigError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  const loadConfig = useCallback(async () => {
    if (!tauri) {
      setConfigLoading(false);
      return;
    }
    setConfigLoading(true);
    try {
      const next = await endpointConfig();
      setConfig(next);
      setForm(formFromPolicy(next.policy));
      setConfigError(null);
    } catch (cause) {
      setConfigError(getErrorMessage(cause));
    } finally {
      setConfigLoading(false);
    }
  }, [tauri]);

  useEffect(() => {
    void loadConfig();
  }, [loadConfig]);

  const sortedEvents = useMemo(() => sortEventsNewestFirst(events), [events]);
  const dlpEvents = useMemo(() => sortedEvents.filter(isDlpEvent), [sortedEvents]);
  const counts = useMemo(() => countEventsByKind(events), [events]);
  const highRiskCount = useMemo(
    () =>
      dlpEvents.filter(
        (event) => event.severity === 'high' || event.severity === 'critical',
      ).length,
    [dlpEvents],
  );

  const savePolicy = async () => {
    if (!config || !form) {
      return;
    }
    setSaving(true);
    setSaveError(null);
    try {
      const nextConfig: EndpointConfig = {
        ...config,
        policy: {
          ...config.policy,
          dlpEnabled: form.dlpEnabled,
          clipboardDlpEnabled: form.clipboardDlpEnabled,
          blockSensitiveClipboard: form.blockSensitiveClipboard,
          sensitiveKeywords: parsePolicyList(form.sensitiveKeywords),
          sensitiveExtensions: parsePolicyList(form.sensitiveExtensions),
          watchedDirectories: parsePolicyList(form.watchedDirectories),
        },
      };
      const savedStatus = await endpointSaveConfig(nextConfig);
      updateStatus(savedStatus);
      const reloaded = await endpointConfig();
      setConfig(reloaded);
      setForm(formFromPolicy(reloaded.policy));
      message.success(t('pages.endpoint.security.editor.saved'));
    } catch (cause) {
      const errorText = t('pages.endpoint.message.saveFailed', {
        message: getErrorMessage(cause),
      });
      setSaveError(errorText);
      message.error(errorText);
    } finally {
      setSaving(false);
    }
  };

  const header = (
    <Reveal>
      <div className={styles.headerBlock}>
        <PageHeader title={t('pages.endpoint.security.title')} />
        <p className={styles.subtitle}>{t('pages.endpoint.security.subtitle')}</p>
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

  const policy = status.policy;
  const clipboardProtected = policy.dlpEnabled && policy.clipboardDlpEnabled;
  const effectiveItems: KeyValueItem[] = [
    {
      label: t('pages.endpoint.security.effective.dlpEnabled'),
      value: t(
        policy.dlpEnabled
          ? 'pages.endpoint.state.enabled'
          : 'pages.endpoint.state.disabled',
      ),
      tone: policy.dlpEnabled ? 'success' : 'default',
    },
    {
      label: t('pages.endpoint.security.effective.clipboardDlp'),
      value: t(
        policy.clipboardDlpEnabled
          ? 'pages.endpoint.state.enabled'
          : 'pages.endpoint.state.disabled',
      ),
    },
    {
      label: t('pages.endpoint.security.effective.blockClipboard'),
      value: t(
        policy.blockSensitiveClipboard
          ? 'pages.endpoint.state.enabled'
          : 'pages.endpoint.state.disabled',
      ),
    },
    {
      label: t('pages.endpoint.security.effective.domainPolicy'),
      value: t(
        policy.domainPolicyEnabled
          ? 'pages.endpoint.state.enabled'
          : 'pages.endpoint.state.disabled',
      ),
      tone: policy.domainPolicyEnabled ? 'success' : 'default',
    },
    {
      label: t('pages.endpoint.security.effective.blockedDomains'),
      value: policy.blockedDomains.length
        ? policy.blockedDomains.join(', ')
        : '--',
      wrap: true,
    },
    {
      label: t('pages.endpoint.security.effective.allowedDomains'),
      value: policy.allowedDomains.length
        ? policy.allowedDomains.join(', ')
        : '--',
      wrap: true,
    },
    {
      label: t('pages.endpoint.security.effective.keywords'),
      value: policy.sensitiveKeywords.length
        ? policy.sensitiveKeywords.join(', ')
        : '--',
      wrap: true,
    },
    {
      label: t('pages.endpoint.security.effective.extensions'),
      value: policy.sensitiveExtensions.length
        ? policy.sensitiveExtensions.join(', ')
        : '--',
      wrap: true,
    },
    {
      label: t('pages.endpoint.security.effective.directories'),
      value: policy.watchedDirectories.length
        ? policy.watchedDirectories.join(', ')
        : t('pages.endpoint.security.effective.defaultDirs'),
      wrap: true,
    },
    {
      label: t('pages.endpoint.security.effective.revision'),
      value: String(status.policyRevision),
    },
  ];

  return (
    <div className={styles.page}>
      {header}

      {error && (
        <Reveal delay={0.03}>
          <Alert type="warning" showIcon title={error} />
        </Reveal>
      )}

      <Reveal className={styles.statsGrid} delay={0.04}>
        <StatTile
          label={t('pages.endpoint.security.summary.dlpAlerts')}
          value={counts.dlp}
          tone={counts.dlp > 0 ? 'danger' : 'default'}
        />
        <StatTile
          label={t('pages.endpoint.security.summary.fileEvents')}
          value={counts.file}
        />
        <StatTile
          label={t('pages.endpoint.security.summary.highRisk')}
          value={highRiskCount}
          tone={highRiskCount > 0 ? 'danger' : 'default'}
        />
        <StatTile
          label={t('pages.endpoint.security.summary.clipboard')}
          value={t(
            clipboardProtected
              ? 'pages.endpoint.state.enabled'
              : 'pages.endpoint.state.disabled',
          )}
          tone={clipboardProtected ? 'success' : 'default'}
        />
      </Reveal>

      <Reveal className={styles.mainGrid} delay={0.06}>
        <SurfaceCard className={styles.card}>
          <div className={styles.cardTitleRow}>
            <span className={styles.cardTitle}>
              <span className={styles.titleIcon}>
                <WarningOutlined />
              </span>
              {t('pages.endpoint.security.alerts.title')}
            </span>
            <Tag>{dlpEvents.length}</Tag>
          </div>
          <p className={styles.warnHint}>
            {t('pages.endpoint.security.alerts.redactionNote')}
          </p>
          {eventsError && <Alert type="warning" showIcon title={eventsError} />}
          {dlpEvents.length === 0 ? (
            <EmptyState
              description={
                eventsLoading
                  ? t('pages.endpoint.loading')
                  : t('pages.endpoint.security.alerts.empty')
              }
            />
          ) : (
            <ul className={styles.alertList}>
              {dlpEvents.map((event) => {
                const detailsText = formatEventDetails(event.details);
                return (
                  <li key={event.eventId} className={styles.alertItem}>
                    <div className={styles.alertTop}>
                      <span className={styles.alertTags}>
                        <EventKindTag kind={event.kind} />
                        <SeverityTag severity={event.severity} />
                      </span>
                      <span className={styles.alertTime}>
                        {formatTimestamp(event.occurredAt)}
                      </span>
                    </div>
                    <span className={styles.alertSummary}>{event.summary}</span>
                    <AlertFields event={event} />
                    {detailsText && (
                      <details open className={styles.detailsBlock}>
                        <summary>{t('pages.endpoint.security.alerts.details')}</summary>
                        <pre className={styles.detailsPre}>{detailsText}</pre>
                      </details>
                    )}
                  </li>
                );
              })}
            </ul>
          )}
        </SurfaceCard>

        <SurfaceCard className={styles.card}>
          <div className={styles.cardTitleRow}>
            <span className={styles.cardTitle}>
              <span className={styles.titleIcon}>
                <SafetyCertificateOutlined />
              </span>
              {t('pages.endpoint.security.effective.title')}
            </span>
          </div>
          <p className={styles.hint}>{t('pages.endpoint.security.effective.note')}</p>
          <KeyValuePanel items={effectiveItems} />
        </SurfaceCard>
      </Reveal>

      <Reveal delay={0.08}>
        <SurfaceCard className={styles.card}>
          <div className={styles.cardTitleRow}>
            <span className={styles.cardTitle}>
              <span className={styles.titleIcon}>
                <FileProtectOutlined />
              </span>
              {t('pages.endpoint.security.editor.title')}
            </span>
            <Button
              icon={<ReloadOutlined />}
              size="small"
              loading={configLoading}
              onClick={() => void loadConfig()}
            >
              {t('pages.endpoint.refresh')}
            </Button>
          </div>
          <p className={styles.hint}>{t('pages.endpoint.security.editor.note')}</p>
          {configError && (
            <Alert
              type="error"
              showIcon
              title={t('pages.endpoint.security.editor.loadFailed', {
                message: configError,
              })}
            />
          )}
          {configLoading && !config ? (
            <EmptyState description={t('pages.endpoint.security.editor.loading')} />
          ) : config && form ? (
            <div className={styles.form}>
              <div className={styles.switchGrid}>
                <div className={styles.switchField}>
                  <span>{t('pages.endpoint.security.editor.dlpEnabled')}</span>
                  <Switch
                    checked={form.dlpEnabled}
                    aria-label={t('pages.endpoint.security.editor.dlpEnabled')}
                    onChange={(checked) =>
                      setForm((current) =>
                        current ? { ...current, dlpEnabled: checked } : current,
                      )
                    }
                  />
                </div>
                <div className={styles.switchField}>
                  <span>{t('pages.endpoint.security.editor.clipboardDlpEnabled')}</span>
                  <Switch
                    checked={form.clipboardDlpEnabled}
                    aria-label={t('pages.endpoint.security.editor.clipboardDlpEnabled')}
                    onChange={(checked) =>
                      setForm((current) =>
                        current ? { ...current, clipboardDlpEnabled: checked } : current,
                      )
                    }
                  />
                </div>
                <div className={styles.switchField}>
                  <span>{t('pages.endpoint.security.editor.blockSensitiveClipboard')}</span>
                  <Switch
                    checked={form.blockSensitiveClipboard}
                    aria-label={t(
                      'pages.endpoint.security.editor.blockSensitiveClipboard',
                    )}
                    onChange={(checked) =>
                      setForm((current) =>
                        current
                          ? { ...current, blockSensitiveClipboard: checked }
                          : current,
                      )
                    }
                  />
                </div>
              </div>
              <div className={styles.fieldGrid}>
                <label className={styles.field}>
                  <span>{t('pages.endpoint.security.editor.sensitiveKeywords')}</span>
                  <Input.TextArea
                    rows={3}
                    value={form.sensitiveKeywords}
                    placeholder={t(
                      'pages.endpoint.security.editor.sensitiveKeywordsPlaceholder',
                    )}
                    onChange={(event) =>
                      setForm((current) =>
                        current
                          ? { ...current, sensitiveKeywords: event.target.value }
                          : current,
                      )
                    }
                  />
                </label>
                <label className={styles.field}>
                  <span>{t('pages.endpoint.security.editor.sensitiveExtensions')}</span>
                  <Input.TextArea
                    rows={3}
                    value={form.sensitiveExtensions}
                    placeholder={t(
                      'pages.endpoint.security.editor.sensitiveExtensionsPlaceholder',
                    )}
                    onChange={(event) =>
                      setForm((current) =>
                        current
                          ? { ...current, sensitiveExtensions: event.target.value }
                          : current,
                      )
                    }
                  />
                </label>
                <label className={`${styles.field} ${styles.fieldFull}`}>
                  <span>{t('pages.endpoint.security.editor.watchedDirectories')}</span>
                  <Input.TextArea
                    rows={2}
                    value={form.watchedDirectories}
                    placeholder={t(
                      'pages.endpoint.security.editor.watchedDirectoriesPlaceholder',
                    )}
                    onChange={(event) =>
                      setForm((current) =>
                        current
                          ? { ...current, watchedDirectories: event.target.value }
                          : current,
                      )
                    }
                  />
                </label>
              </div>
              {saveError && <Alert type="error" showIcon title={saveError} />}
              <div className={styles.footerRow}>
                <Button
                  type="primary"
                  icon={<SaveOutlined />}
                  loading={saving}
                  onClick={() => void savePolicy()}
                >
                  {t(
                    saving
                      ? 'pages.endpoint.security.editor.saving'
                      : 'pages.endpoint.security.editor.save',
                  )}
                </Button>
              </div>
            </div>
          ) : (
            !configLoading && <EmptyState description={t('pages.endpoint.unavailable')} />
          )}
        </SurfaceCard>
      </Reveal>
    </div>
  );
}
