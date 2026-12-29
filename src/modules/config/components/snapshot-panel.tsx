import { EmptyState, SurfaceCard } from '@/components';
import { useTranslation } from '@/locales';
import { formatPlatform } from '@/utils';
import {
  CameraOutlined,
  FileSearchOutlined,
  FolderOpenOutlined,
  FolderOutlined,
  InfoCircleOutlined,
  RollbackOutlined,
  SaveOutlined,
} from '@ant-design/icons';
import { Alert, App, Button, Input } from 'antd';
import { useState } from 'react';
import type { ReactElement } from 'react';

import type { TuningConfigController } from '../hooks/use-tuning-config';
import { reportCounts, type SnapshotSource, type TuningSnapshot } from '../model';
import { ApplyReportView } from './apply-report-view';
import { SnapshotPreview } from './snapshot-preview';
import useStyles from '../style';

const DEFAULT_PATH = 'string-bag-snapshot.json';

interface SnapshotPanelProps {
  state: TuningConfigController;
}

export function SnapshotPanel({ state }: SnapshotPanelProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { message } = App.useApp();
  const { available } = state;
  const { applyingProfile } = state.apply;
  const {
    captured,
    capturing,
    captureError,
    capture,
    clearCaptureError,
    savedFile,
    savingFile,
    saveError,
    save,
    clearSaveError,
    clearSavedFile,
    loadedFile,
    loadingFile,
    loadError,
    load,
    clearLoadError,
    restoring,
    restoreError,
    restoreReport,
    restore,
    clearRestoreError,
    clearRestoreReport,
  } = state.snapshots;

  const [path, setPath] = useState(DEFAULT_PATH);

  const snapshotToSave = captured ?? loadedFile;
  const networkBusy = applyingProfile !== null || restoring !== null;

  const handleCapture = async () => {
    const snapshot = await capture();
    if (snapshot) {
      message.success(t('pages.config.snapshots.captureSuccess'));
    }
  };

  const handleRestore = async (snapshot: TuningSnapshot, source: SnapshotSource) => {
    const report = await restore(snapshot, source);
    if (!report) {
      return;
    }
    const failed = reportCounts(report).failed;
    if (failed > 0) {
      message.warning(t('pages.config.snapshots.restorePartial', { failed }));
    } else {
      message.success(t('pages.config.snapshots.restoreSuccess'));
    }
  };

  const handleSave = async () => {
    if (!snapshotToSave) {
      return;
    }
    const trimmed = path.trim();
    if (!trimmed) {
      message.warning(t('pages.config.snapshots.files.pathRequired'));
      return;
    }
    const result = await save(snapshotToSave, trimmed);
    if (result) {
      message.success(t('pages.config.snapshots.files.saveSuccess'));
    }
  };

  const handleLoad = async () => {
    const trimmed = path.trim();
    if (!trimmed) {
      message.warning(t('pages.config.snapshots.files.pathRequired'));
      return;
    }
    const snapshot = await load(trimmed);
    if (snapshot) {
      message.success(t('pages.config.snapshots.files.loadSuccess'));
    }
  };

  const sourceLabel = snapshotToSave
    ? captured
      ? t('pages.config.snapshots.files.sourceCaptured')
      : t('pages.config.snapshots.files.sourceLoaded')
    : t('pages.config.snapshots.files.sourceNone');

  return (
    <div className={styles.section}>
      <SurfaceCard className={styles.sectionCard}>
        <div className={styles.sectionHeader}>
          <div className={styles.sectionHeading}>
            <h2 className={styles.sectionTitle}>
              <CameraOutlined className={styles.sectionTitleIcon} />
              {t('pages.config.snapshots.capturedTitle')}
            </h2>
            <p className={styles.sectionSubtitle}>
              {t('pages.config.snapshots.capturedDesc')}
            </p>
          </div>
          <div className={styles.sectionActions}>
            <Button
              type="primary"
              icon={<CameraOutlined />}
              loading={capturing}
              disabled={!available || capturing || networkBusy}
              className={styles.primaryButton}
              onClick={() => void handleCapture()}
            >
              {capturing
                ? t('pages.config.snapshots.capturing')
                : t('pages.config.snapshots.capture')}
            </Button>
            <Button
              icon={<RollbackOutlined />}
              loading={restoring === 'captured'}
              disabled={
                !available ||
                captured === null ||
                capturing ||
                applyingProfile !== null ||
                (restoring !== null && restoring !== 'captured')
              }
              className={styles.secondaryButton}
              onClick={() => {
                if (captured) {
                  void handleRestore(captured, 'captured');
                }
              }}
            >
              {restoring === 'captured'
                ? t('pages.config.snapshots.restoring')
                : t('pages.config.snapshots.restore')}
            </Button>
          </div>
        </div>

        {captureError && (
          <Alert
            type="error"
            showIcon
            closable={{ onClose: clearCaptureError, 'aria-label': t('pages.config.close') }}
            title={t('pages.config.snapshots.captureFailed')}
            description={captureError}
          />
        )}

        {!available ? (
          <EmptyState description={t('pages.config.offline.empty')} />
        ) : captured ? (
          <SnapshotPreview snapshot={captured} />
        ) : (
          <EmptyState
            description={
              <span className={styles.emptyText}>
                <span className={styles.emptyTitle}>
                  {t('pages.config.snapshots.emptyTitle')}
                </span>
                <span className={styles.emptyHint}>
                  {t('pages.config.snapshots.emptyHint')}
                </span>
              </span>
            }
          />
        )}
      </SurfaceCard>

      {restoreError?.source === 'captured' && (
        <Alert
          type="error"
          showIcon
          closable={{ onClose: clearRestoreError, 'aria-label': t('pages.config.close') }}
          title={t('pages.config.snapshots.restoreFailed')}
          description={restoreError.message}
        />
      )}
      {restoreReport?.snapshotSource === 'captured' && (
        <ApplyReportView state={restoreReport} onDismiss={clearRestoreReport} />
      )}

      <SurfaceCard className={styles.sectionCard}>
        <div className={styles.sectionHeader}>
          <div className={styles.sectionHeading}>
            <h2 className={styles.sectionTitle}>
              <FolderOpenOutlined className={styles.sectionTitleIcon} />
              {t('pages.config.snapshots.files.title')}
            </h2>
            <p className={styles.sectionSubtitle}>{t('pages.config.snapshots.files.desc')}</p>
          </div>
        </div>

        <div className={styles.fileField}>
          <label className={styles.fieldLabel} htmlFor="config-snapshot-path">
            {t('pages.config.snapshots.files.pathLabel')}
          </label>
          <Input
            id="config-snapshot-path"
            prefix={<FolderOutlined />}
            placeholder={t('pages.config.snapshots.files.pathPlaceholder')}
            aria-label={t('pages.config.snapshots.files.pathLabel')}
            value={path}
            disabled={!available}
            onChange={(event) => setPath(event.target.value)}
            className={styles.pathInput}
          />
        </div>

        <div
          className={cx(
            styles.sourceHint,
            snapshotToSave === null && styles.sourceHintEmpty,
          )}
        >
          <InfoCircleOutlined />
          {sourceLabel}
        </div>

        <div className={styles.fileActions}>
          <Button
            icon={<SaveOutlined />}
            loading={savingFile}
            disabled={
              !available || savingFile || loadingFile || snapshotToSave === null
            }
            className={styles.secondaryButton}
            onClick={() => void handleSave()}
          >
            {savingFile
              ? t('pages.config.snapshots.files.saving')
              : t('pages.config.snapshots.files.save')}
          </Button>
          <Button
            icon={<FolderOpenOutlined />}
            loading={loadingFile}
            disabled={!available || loadingFile || savingFile}
            className={styles.secondaryButton}
            onClick={() => void handleLoad()}
          >
            {loadingFile
              ? t('pages.config.snapshots.files.loading')
              : t('pages.config.snapshots.files.load')}
          </Button>
        </div>

        {savedFile && (
          <Alert
            type="success"
            showIcon
            closable={{ onClose: clearSavedFile, 'aria-label': t('pages.config.close') }}
            title={t('pages.config.snapshots.files.saveSuccess')}
            description={t('pages.config.snapshots.files.savedMeta', {
              path: savedFile.path,
              platform: formatPlatform(savedFile.platform),
              entries: savedFile.entries,
            })}
          />
        )}
        {saveError && (
          <Alert
            type="error"
            showIcon
            closable={{ onClose: clearSaveError, 'aria-label': t('pages.config.close') }}
            title={t('pages.config.snapshots.files.saveFailed')}
            description={saveError}
          />
        )}
        {loadError && (
          <Alert
            type="error"
            showIcon
            closable={{ onClose: clearLoadError, 'aria-label': t('pages.config.close') }}
            title={t('pages.config.snapshots.files.loadFailed')}
            description={loadError}
          />
        )}

        <div className={styles.loadedSection}>
          {loadedFile ? (
            <>
              <div className={styles.loadedHeader}>
                <div className={styles.loadedHeading}>
                  <span className={styles.loadedTitle}>
                    <FolderOpenOutlined />
                    {t('pages.config.snapshots.files.loadedTitle')}
                  </span>
                  <span className={styles.loadedHint}>
                    {t('pages.config.snapshots.files.loadedHint')}
                  </span>
                </div>
                <Button
                  icon={<RollbackOutlined />}
                  loading={restoring === 'loaded'}
                  disabled={
                    !available ||
                    capturing ||
                    applyingProfile !== null ||
                    (restoring !== null && restoring !== 'loaded')
                  }
                  className={styles.secondaryButton}
                  onClick={() => void handleRestore(loadedFile, 'loaded')}
                >
                  {restoring === 'loaded'
                    ? t('pages.config.snapshots.restoring')
                    : t('pages.config.snapshots.restore')}
                </Button>
              </div>
              <SnapshotPreview snapshot={loadedFile} />
            </>
          ) : (
            <div className={styles.loadedPlaceholder}>
              <FileSearchOutlined className={styles.placeholderIcon} />
              <span>{t('pages.config.snapshots.files.loadFirst')}</span>
            </div>
          )}
        </div>
      </SurfaceCard>

      {restoreError?.source === 'loaded' && (
        <Alert
          type="error"
          showIcon
          closable={{ onClose: clearRestoreError, 'aria-label': t('pages.config.close') }}
          title={t('pages.config.snapshots.restoreFailed')}
          description={restoreError.message}
        />
      )}
      {restoreReport?.snapshotSource === 'loaded' && (
        <ApplyReportView state={restoreReport} onDismiss={clearRestoreReport} />
      )}
    </div>
  );
}
