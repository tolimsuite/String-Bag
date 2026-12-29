import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import { useCallback, useEffect, useRef, useState } from 'react';

import {
  reportCounts,
  type AccelerationInfo,
  type ApplyReport,
  type LastAppliedSnapshot,
  type ReportState,
  type RestoreError,
  type RestoringTarget,
  type SnapshotFileReport,
  type SnapshotSource,
  type Tunable,
  type TuningProfile,
  type TuningSnapshot,
} from '../model';
import {
  applyProfile as applyProfileCommand,
  getConfigOverview,
  listTunables,
  loadSnapshotFile,
  restoreSnapshot as restoreSnapshotCommand,
  saveSnapshotFile,
  tuningProfiles,
  tuningSnapshot,
} from '../requests';

export function useTuningConfig() {
  const available = isTauriRuntime();

  const [acceleration, setAcceleration] = useState<AccelerationInfo | null>(null);
  const [overviewLoading, setOverviewLoading] = useState(available);

  const [tunables, setTunables] = useState<Tunable[]>([]);
  const [tunablesLoading, setTunablesLoading] = useState(available);
  const [tunablesError, setTunablesError] = useState<string | null>(null);

  const [profiles, setProfiles] = useState<TuningProfile[]>([]);
  const [profilesLoading, setProfilesLoading] = useState(available);
  const [profilesError, setProfilesError] = useState<string | null>(null);

  const [refreshing, setRefreshing] = useState(false);

  const [applyingProfile, setApplyingProfile] = useState<string | null>(null);
  const [lastApplied, setLastApplied] = useState<LastAppliedSnapshot | null>(null);
  const [profileReport, setProfileReport] = useState<ReportState | null>(null);
  const [profileError, setProfileError] = useState<string | null>(null);

  const [captured, setCaptured] = useState<TuningSnapshot | null>(null);
  const [capturing, setCapturing] = useState(false);
  const [captureError, setCaptureError] = useState<string | null>(null);

  const [savedFile, setSavedFile] = useState<SnapshotFileReport | null>(null);
  const [savingFile, setSavingFile] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  const [loadedFile, setLoadedFile] = useState<TuningSnapshot | null>(null);
  const [loadingFile, setLoadingFile] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [restoring, setRestoring] = useState<RestoringTarget | null>(null);
  const [restoreError, setRestoreError] = useState<RestoreError | null>(null);
  const [restoreReport, setRestoreReport] = useState<ReportState | null>(null);

  const overviewRequestRef = useRef(0);
  const tunablesRequestRef = useRef(0);
  const profilesRequestRef = useRef(0);

  const loadOverview = useCallback(async (): Promise<void> => {
    if (!isTauriRuntime()) {
      return;
    }
    const requestId = overviewRequestRef.current + 1;
    overviewRequestRef.current = requestId;
    setOverviewLoading(true);
    try {
      const snapshot = await getConfigOverview();
      if (requestId !== overviewRequestRef.current) {
        return;
      }
      setAcceleration(snapshot.acceleration);
    } catch {
      if (requestId === overviewRequestRef.current) {
        setAcceleration(null);
      }
    } finally {
      if (requestId === overviewRequestRef.current) {
        setOverviewLoading(false);
      }
    }
  }, []);

  const loadTunables = useCallback(async (): Promise<void> => {
    if (!isTauriRuntime()) {
      return;
    }
    const requestId = tunablesRequestRef.current + 1;
    tunablesRequestRef.current = requestId;
    setTunablesLoading(true);
    try {
      const items = await listTunables();
      if (requestId !== tunablesRequestRef.current) {
        return;
      }
      setTunables(items);
      setTunablesError(null);
    } catch (error) {
      if (requestId === tunablesRequestRef.current) {
        setTunablesError(getErrorMessage(error));
      }
    } finally {
      if (requestId === tunablesRequestRef.current) {
        setTunablesLoading(false);
      }
    }
  }, []);

  const loadProfiles = useCallback(async (): Promise<void> => {
    if (!isTauriRuntime()) {
      return;
    }
    const requestId = profilesRequestRef.current + 1;
    profilesRequestRef.current = requestId;
    setProfilesLoading(true);
    try {
      const items = await tuningProfiles();
      if (requestId !== profilesRequestRef.current) {
        return;
      }
      setProfiles(items);
      setProfilesError(null);
    } catch (error) {
      if (requestId === profilesRequestRef.current) {
        setProfilesError(getErrorMessage(error));
      }
    } finally {
      if (requestId === profilesRequestRef.current) {
        setProfilesLoading(false);
      }
    }
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }
    void loadOverview();
    void loadProfiles();
    void loadTunables();
  }, [loadOverview, loadProfiles, loadTunables]);

  const refreshAll = useCallback(async (): Promise<void> => {
    if (!isTauriRuntime()) {
      return;
    }
    setRefreshing(true);
    try {
      await Promise.allSettled([loadOverview(), loadProfiles(), loadTunables()]);
    } finally {
      setRefreshing(false);
    }
  }, [loadOverview, loadProfiles, loadTunables]);

  const applyProfileAction = useCallback(
    async (profile: TuningProfile): Promise<ApplyReport | null> => {
      if (!isTauriRuntime()) {
        return null;
      }
      setApplyingProfile(profile.name);
      setProfileError(null);
      setProfileReport(null);
      try {
        const report = await applyProfileCommand(profile);
        const at = Math.floor(Date.now() / 1000);
        setProfileReport({
          report,
          context: 'profile',
          profileName: profile.name,
          at,
          snapshotSource: null,
        });
        if (report.snapshot) {
          setLastApplied({ snapshot: report.snapshot, profileName: profile.name });
        }
        await loadTunables();
        void loadOverview();
        return report;
      } catch (error) {
        setProfileError(getErrorMessage(error));
        return null;
      } finally {
        setApplyingProfile(null);
      }
    },
    [loadOverview, loadTunables],
  );

  const rollbackAction = useCallback(async (): Promise<ApplyReport | null> => {
    if (!isTauriRuntime() || !lastApplied) {
      return null;
    }
    setRestoring('rollback');
    setProfileError(null);
    setProfileReport(null);
    try {
      const report = await restoreSnapshotCommand(lastApplied.snapshot);
      setProfileReport({
        report,
        context: 'rollback',
        profileName: lastApplied.profileName,
        at: Math.floor(Date.now() / 1000),
        snapshotSource: null,
      });
      if (reportCounts(report).failed === 0) {
        setLastApplied(null);
      }
      await loadTunables();
      void loadOverview();
      return report;
    } catch (error) {
      setProfileError(getErrorMessage(error));
      return null;
    } finally {
      setRestoring(null);
    }
  }, [lastApplied, loadOverview, loadTunables]);

  const restoreAction = useCallback(
    async (snapshot: TuningSnapshot, source: SnapshotSource): Promise<ApplyReport | null> => {
      if (!isTauriRuntime()) {
        return null;
      }
      setRestoring(source);
      setRestoreError(null);
      setRestoreReport(null);
      try {
        const report = await restoreSnapshotCommand(snapshot);
        setRestoreReport({
          report,
          context: 'restore',
          profileName: null,
          at: Math.floor(Date.now() / 1000),
          snapshotSource: source,
        });
        await loadTunables();
        void loadOverview();
        return report;
      } catch (error) {
        setRestoreError({ message: getErrorMessage(error), source });
        return null;
      } finally {
        setRestoring(null);
      }
    },
    [loadOverview, loadTunables],
  );

  const captureAction = useCallback(async (): Promise<TuningSnapshot | null> => {
    if (!isTauriRuntime()) {
      return null;
    }
    setCapturing(true);
    setCaptureError(null);
    try {
      const snapshot = await tuningSnapshot();
      setCaptured(snapshot);
      return snapshot;
    } catch (error) {
      setCaptureError(getErrorMessage(error));
      return null;
    } finally {
      setCapturing(false);
    }
  }, []);

  const saveAction = useCallback(
    async (snapshot: TuningSnapshot, path: string): Promise<SnapshotFileReport | null> => {
      if (!isTauriRuntime()) {
        return null;
      }
      setSavingFile(true);
      setSaveError(null);
      setSavedFile(null);
      try {
        const result = await saveSnapshotFile(snapshot, path);
        setSavedFile(result);
        return result;
      } catch (error) {
        setSaveError(getErrorMessage(error));
        return null;
      } finally {
        setSavingFile(false);
      }
    },
    [],
  );

  const loadAction = useCallback(async (path: string): Promise<TuningSnapshot | null> => {
    if (!isTauriRuntime()) {
      return null;
    }
    setLoadingFile(true);
    setLoadError(null);
    setLoadedFile(null);
    try {
      const snapshot = await loadSnapshotFile(path);
      setLoadedFile(snapshot);
      return snapshot;
    } catch (error) {
      setLoadError(getErrorMessage(error));
      return null;
    } finally {
      setLoadingFile(false);
    }
  }, []);

  const busy = applyingProfile !== null || restoring !== null;

  return {
    available,
    acceleration,
    overviewLoading,
    refreshing,
    busy,
    refreshAll,
    tunables: {
      items: tunables,
      loading: tunablesLoading,
      error: tunablesError,
      reload: loadTunables,
      clearError: () => setTunablesError(null),
    },
    profiles: {
      items: profiles,
      loading: profilesLoading,
      error: profilesError,
      reload: loadProfiles,
      clearError: () => setProfilesError(null),
    },
    apply: {
      applyingProfile,
      lastApplied,
      report: profileReport,
      error: profileError,
      apply: applyProfileAction,
      rollback: rollbackAction,
      clearError: () => setProfileError(null),
      clearReport: () => setProfileReport(null),
    },
    snapshots: {
      captured,
      capturing,
      captureError,
      capture: captureAction,
      clearCaptureError: () => setCaptureError(null),
      savedFile,
      savingFile,
      saveError,
      save: saveAction,
      clearSaveError: () => setSaveError(null),
      clearSavedFile: () => setSavedFile(null),
      loadedFile,
      loadingFile,
      loadError,
      load: loadAction,
      clearLoadError: () => setLoadError(null),
      restoring,
      restoreError,
      restoreReport,
      restore: restoreAction,
      clearRestoreError: () => setRestoreError(null),
      clearRestoreReport: () => setRestoreReport(null),
    },
  };
}

export type TuningConfigController = ReturnType<typeof useTuningConfig>;
