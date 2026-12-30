import {
  EmptyState,
  PageHeader,
  Reveal,
  SurfaceCard,
} from '@/components';
import { useTranslation } from '@/locales';
import { EndpointOfflineAlert } from '@/modules/device/components/endpoint-offline-alert';
import { useEndpointStatus } from '@/modules/device/hooks/use-endpoint';
import {
  endpointConfig,
  endpointSaveConfig,
  formatPolicyList,
  parsePolicyList,
  type EndpointConfig,
} from '@/modules/device/shared';
import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import {
  CloudServerOutlined,
  ReloadOutlined,
  SaveOutlined,
  SettingOutlined,
  SlidersOutlined,
  ToolOutlined,
} from '@ant-design/icons';
import { history } from '@umijs/max';
import { Alert, App, Button, Input, InputNumber, Switch, Tag } from 'antd';
import { useCallback, useEffect, useState } from 'react';
import type { ReactElement, ReactNode } from 'react';

import useStyles from './style';

interface SettingsFormState {
  deviceName: string;
  serverUrl: string;
  enrollmentToken: string;
  autoLaunch: boolean;
  silentStart: boolean;
  backgroundMode: boolean;
  activityEnabled: boolean;
  activityIntervalSecs: number;
  processTrackingEnabled: boolean;
  communicationTrackingEnabled: boolean;
  internetTrackingEnabled: boolean;
  domainPolicyEnabled: boolean;
  blockedDomains: string;
  allowedDomains: string;
  screenRecordingEnabled: boolean;
  recordingFrameIntervalSecs: number;
}

function formFromConfig(config: EndpointConfig): SettingsFormState {
  return {
    deviceName: config.deviceName,
    serverUrl: config.serverUrl,
    enrollmentToken: config.enrollmentToken,
    autoLaunch: config.autoLaunch,
    silentStart: config.silentStart,
    backgroundMode: config.backgroundMode,
    activityEnabled: config.policy.activityEnabled,
    activityIntervalSecs: config.policy.activityIntervalSecs,
    processTrackingEnabled: config.policy.processTrackingEnabled,
    communicationTrackingEnabled: config.policy.communicationTrackingEnabled,
    internetTrackingEnabled: config.policy.internetTrackingEnabled,
    domainPolicyEnabled: config.policy.domainPolicyEnabled,
    blockedDomains: formatPolicyList(config.policy.blockedDomains),
    allowedDomains: formatPolicyList(config.policy.allowedDomains),
    screenRecordingEnabled: config.policy.screenRecordingEnabled,
    recordingFrameIntervalSecs: config.policy.recordingFrameIntervalSecs,
  };
}

function CardTitle({
  icon,
  title,
}: {
  icon: ReactNode;
  title: string;
}): ReactElement {
  const { styles } = useStyles();
  return (
    <div className={styles.cardTitleRow}>
      <span className={styles.cardTitle}>
        <span className={styles.titleIcon}>{icon}</span>
        {title}
      </span>
    </div>
  );
}

export default function SettingsPage(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { message } = App.useApp();
  const tauri = isTauriRuntime();
  const { status, error: statusError, updateStatus } = useEndpointStatus();
  const [config, setConfig] = useState<EndpointConfig | null>(null);
  const [form, setForm] = useState<SettingsFormState | null>(null);
  const [configLoading, setConfigLoading] = useState(() => tauri);
  const [configError, setConfigError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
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
      setForm(formFromConfig(next));
      setConfigError(null);
      setSaved(false);
      setSaveError(null);
    } catch (cause) {
      setConfigError(getErrorMessage(cause));
    } finally {
      setConfigLoading(false);
    }
  }, [tauri]);

  useEffect(() => {
    void loadConfig();
  }, [loadConfig]);

  const patchForm = (patch: Partial<SettingsFormState>) => {
    setSaved(false);
    setSaveError(null);
    setForm((current) => (current ? { ...current, ...patch } : current));
  };

  const save = async () => {
    if (!config || !form) {
      return;
    }
    setSaving(true);
    setSaved(false);
    setSaveError(null);
    try {
      const nextConfig: EndpointConfig = {
        ...config,
        deviceName: form.deviceName,
        serverUrl: form.serverUrl,
        enrollmentToken: form.enrollmentToken,
        autoLaunch: form.autoLaunch,
        silentStart: form.silentStart,
        backgroundMode: form.backgroundMode,
        policy: {
          ...config.policy,
          activityEnabled: form.activityEnabled,
          activityIntervalSecs: form.activityIntervalSecs,
          processTrackingEnabled: form.processTrackingEnabled,
          communicationTrackingEnabled: form.communicationTrackingEnabled,
          internetTrackingEnabled: form.internetTrackingEnabled,
          domainPolicyEnabled: form.domainPolicyEnabled,
          blockedDomains: parsePolicyList(form.blockedDomains),
          allowedDomains: parsePolicyList(form.allowedDomains),
          screenRecordingEnabled: form.screenRecordingEnabled,
          recordingFrameIntervalSecs: form.recordingFrameIntervalSecs,
        },
      };
      const savedStatus = await endpointSaveConfig(nextConfig);
      updateStatus(savedStatus);
      const reloaded = await endpointConfig();
      setConfig(reloaded);
      setForm(formFromConfig(reloaded));
      setSaved(true);
      message.success(t('pages.endpoint.settings.saved'));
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
        <PageHeader title={t('pages.endpoint.settings.title')} />
        <p className={styles.subtitle}>{t('pages.endpoint.settings.subtitle')}</p>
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

  if (!config || !form) {
    return (
      <div className={styles.page}>
        {header}
        {configError && (
          <Reveal delay={0.04}>
            <Alert
              type="error"
              showIcon
              title={t('pages.endpoint.settings.loadConfigFailed', {
                message: configError,
              })}
              action={
                <Button size="small" onClick={() => void loadConfig()}>
                  {t('pages.endpoint.retry')}
                </Button>
              }
            />
          </Reveal>
        )}
        <Reveal delay={0.08}>
          <SurfaceCard>
            <EmptyState
              description={
                configLoading
                  ? t('pages.endpoint.settings.loadingConfig')
                  : t('pages.endpoint.unavailable')
              }
            >
              {!configLoading && (
                <Button onClick={() => void loadConfig()}>
                  {t('pages.endpoint.retry')}
                </Button>
              )}
            </EmptyState>
          </SurfaceCard>
        </Reveal>
      </div>
    );
  }

  const registered = status?.registered === true;
  const deviceCode = status?.deviceCode ?? '';

  return (
    <div className={styles.page}>
      {header}

      {statusError && (
        <Reveal delay={0.03}>
          <Alert type="warning" showIcon title={statusError} />
        </Reveal>
      )}

      <Reveal delay={0.04}>
        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<CloudServerOutlined />}
            title={t('pages.endpoint.settings.connection.title')}
          />
          <div className={styles.form}>
            <div className={styles.fieldGrid}>
              <label className={styles.field}>
                <span>{t('pages.endpoint.settings.connection.serverUrl')}</span>
                <Input
                  value={form.serverUrl}
                  placeholder={t(
                    'pages.endpoint.settings.connection.serverUrlPlaceholder',
                  )}
                  onChange={(event) => patchForm({ serverUrl: event.target.value })}
                />
              </label>
              <label className={styles.field}>
                <span>{t('pages.endpoint.settings.connection.enrollmentToken')}</span>
                <Input.Password
                  value={form.enrollmentToken}
                  placeholder={t(
                    'pages.endpoint.settings.connection.enrollmentTokenPlaceholder',
                  )}
                  onChange={(event) =>
                    patchForm({ enrollmentToken: event.target.value })
                  }
                />
              </label>
              <label className={styles.field}>
                <span>{t('pages.endpoint.settings.connection.deviceName')}</span>
                <Input
                  value={form.deviceName}
                  placeholder={t(
                    'pages.endpoint.settings.connection.deviceNamePlaceholder',
                  )}
                  onChange={(event) => patchForm({ deviceName: event.target.value })}
                />
              </label>
              <label className={styles.field}>
                <span>{t('pages.endpoint.settings.connection.deviceUid')}</span>
                <Input value={config.deviceUid} readOnly />
              </label>
            </div>
            <p className={styles.hint}>
              {t('pages.endpoint.settings.connection.registrationHint')}
            </p>
            <div className={styles.registrationRow}>
              <Tag color={registered ? 'success' : 'default'}>
                {registered && deviceCode
                  ? t('pages.endpoint.settings.connection.registeredAs', {
                      code: deviceCode,
                    })
                  : t('pages.endpoint.settings.connection.notRegistered')}
              </Tag>
            </div>
          </div>
        </SurfaceCard>
      </Reveal>

      <Reveal className={styles.gridTwo} delay={0.06}>
        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<SettingOutlined />}
            title={t('pages.endpoint.settings.background.title')}
          />
          <div className={styles.backgroundList}>
            <div className={styles.switchField}>
              <span>{t('pages.endpoint.settings.background.autoLaunch')}</span>
              <Switch
                checked={form.autoLaunch}
                aria-label={t('pages.endpoint.settings.background.autoLaunch')}
                onChange={(checked) => patchForm({ autoLaunch: checked })}
              />
            </div>
            <div className={styles.switchField}>
              <span>{t('pages.endpoint.settings.background.silentStart')}</span>
              <Switch
                checked={form.silentStart}
                aria-label={t('pages.endpoint.settings.background.silentStart')}
                onChange={(checked) => patchForm({ silentStart: checked })}
              />
            </div>
            <div className={styles.switchField}>
              <span>{t('pages.endpoint.settings.background.backgroundMode')}</span>
              <Switch
                checked={form.backgroundMode}
                aria-label={t('pages.endpoint.settings.background.backgroundMode')}
                onChange={(checked) => patchForm({ backgroundMode: checked })}
              />
            </div>
          </div>
          <p className={styles.hint}>
            {t('pages.endpoint.settings.background.hint')}
          </p>
        </SurfaceCard>

        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<ToolOutlined />}
            title={t('pages.endpoint.settings.advanced.title')}
          />
          <p className={styles.hint}>
            {t('pages.endpoint.settings.advanced.desc')}
          </p>
          <div className={styles.advancedLinks}>
            <Button type="link" onClick={() => history.push('/tools')}>
              {t('pages.endpoint.settings.advanced.tools')}
            </Button>
            <Button type="link" onClick={() => history.push('/config')}>
              {t('pages.endpoint.settings.advanced.config')}
            </Button>
            <Button type="link" onClick={() => history.push('/requests')}>
              {t('pages.endpoint.settings.advanced.requests')}
            </Button>
            <Button type="link" onClick={() => history.push('/traffic')}>
              {t('pages.endpoint.settings.advanced.traffic')}
            </Button>
          </div>
          <Button
            className={styles.reloadButton}
            icon={<ReloadOutlined />}
            loading={configLoading}
            onClick={() => void loadConfig()}
          >
            {t('pages.endpoint.refresh')}
          </Button>
        </SurfaceCard>
      </Reveal>

      <Reveal delay={0.08}>
        <SurfaceCard className={styles.card}>
          <CardTitle
            icon={<SlidersOutlined />}
            title={t('pages.endpoint.settings.capture.title')}
          />
          <div className={styles.form}>
            <div className={styles.switchGrid}>
              <div className={styles.switchField}>
                <span>{t('pages.endpoint.settings.capture.activityEnabled')}</span>
                <Switch
                  checked={form.activityEnabled}
                  aria-label={t('pages.endpoint.settings.capture.activityEnabled')}
                  onChange={(checked) => patchForm({ activityEnabled: checked })}
                />
              </div>
              <div className={styles.switchField}>
                <span>
                  {t('pages.endpoint.settings.capture.processTrackingEnabled')}
                </span>
                <Switch
                  checked={form.processTrackingEnabled}
                  aria-label={t(
                    'pages.endpoint.settings.capture.processTrackingEnabled',
                  )}
                  onChange={(checked) =>
                    patchForm({ processTrackingEnabled: checked })
                  }
                />
              </div>
              <div className={styles.switchField}>
                <span>
                  {t('pages.endpoint.settings.capture.communicationTrackingEnabled')}
                </span>
                <Switch
                  checked={form.communicationTrackingEnabled}
                  aria-label={t(
                    'pages.endpoint.settings.capture.communicationTrackingEnabled',
                  )}
                  onChange={(checked) =>
                    patchForm({ communicationTrackingEnabled: checked })
                  }
                />
              </div>
              <div className={styles.switchField}>
                <span>
                  {t('pages.endpoint.settings.capture.internetTrackingEnabled')}
                </span>
                <Switch
                  checked={form.internetTrackingEnabled}
                  aria-label={t(
                    'pages.endpoint.settings.capture.internetTrackingEnabled',
                  )}
                  onChange={(checked) =>
                    patchForm({ internetTrackingEnabled: checked })
                  }
                />
              </div>
              <div className={styles.switchField}>
                <span>
                  {t('pages.endpoint.settings.capture.domainPolicyEnabled')}
                </span>
                <Switch
                  checked={form.domainPolicyEnabled}
                  aria-label={t(
                    'pages.endpoint.settings.capture.domainPolicyEnabled',
                  )}
                  onChange={(checked) =>
                    patchForm({ domainPolicyEnabled: checked })
                  }
                />
              </div>
              <div className={styles.switchField}>
                <span>
                  {t('pages.endpoint.settings.capture.screenRecordingEnabled')}
                </span>
                <Switch
                  checked={form.screenRecordingEnabled}
                  aria-label={t(
                    'pages.endpoint.settings.capture.screenRecordingEnabled',
                  )}
                  onChange={(checked) =>
                    patchForm({ screenRecordingEnabled: checked })
                  }
                />
              </div>
            </div>
            <div className={styles.fieldGrid}>
              <label className={styles.field}>
                <span>
                  {t('pages.endpoint.settings.capture.activityIntervalSecs')}
                </span>
                <InputNumber
                  style={{ width: '100%' }}
                  min={5}
                  max={3600}
                  value={form.activityIntervalSecs}
                  onChange={(value) =>
                    patchForm({
                      activityIntervalSecs:
                        typeof value === 'number'
                          ? value
                          : form.activityIntervalSecs,
                    })
                  }
                />
              </label>
              <label className={styles.field}>
                <span>
                  {t('pages.endpoint.settings.capture.recordingFrameIntervalSecs')}
                </span>
                <InputNumber
                  style={{ width: '100%' }}
                  min={2}
                  max={120}
                  value={form.recordingFrameIntervalSecs}
                  onChange={(value) =>
                    patchForm({
                      recordingFrameIntervalSecs:
                        typeof value === 'number'
                          ? value
                          : form.recordingFrameIntervalSecs,
                    })
                  }
                />
              </label>
            </div>
            <div className={styles.fieldGrid}>
              <label className={styles.field}>
                <span>
                  {t('pages.endpoint.settings.capture.blockedDomains')}
                </span>
                <Input.TextArea
                  rows={3}
                  value={form.blockedDomains}
                  placeholder={t(
                    'pages.endpoint.settings.capture.blockedDomainsPlaceholder',
                  )}
                  onChange={(event) =>
                    patchForm({ blockedDomains: event.target.value })
                  }
                />
              </label>
              <label className={styles.field}>
                <span>
                  {t('pages.endpoint.settings.capture.allowedDomains')}
                </span>
                <Input.TextArea
                  rows={3}
                  value={form.allowedDomains}
                  placeholder={t(
                    'pages.endpoint.settings.capture.allowedDomainsPlaceholder',
                  )}
                  onChange={(event) =>
                    patchForm({ allowedDomains: event.target.value })
                  }
                />
              </label>
            </div>
            <p className={styles.hint}>
              {t('pages.endpoint.settings.capture.domainPolicyHint')}
            </p>
            <p className={styles.hint}>
              {t('pages.endpoint.settings.capture.policyHint')}
            </p>
            <p className={styles.hint}>
              {t('pages.endpoint.settings.capture.range')}
            </p>
            {saveError && <Alert type="error" showIcon title={saveError} />}
            {saved && (
              <Alert
                type="success"
                showIcon
                title={t('pages.endpoint.settings.saved')}
              />
            )}
            <div className={styles.footerRow}>
              <span className={styles.hint}>
                {t('pages.endpoint.settings.connection.registrationHint')}
              </span>
              <Button
                type="primary"
                icon={<SaveOutlined />}
                loading={saving}
                onClick={() => void save()}
              >
                {t(
                  saving
                    ? 'pages.endpoint.settings.saving'
                    : 'pages.endpoint.settings.save',
                )}
              </Button>
            </div>
          </div>
        </SurfaceCard>
      </Reveal>
    </div>
  );
}
