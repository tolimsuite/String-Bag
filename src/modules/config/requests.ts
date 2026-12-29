import { callCommand } from '@/requests';

import type {
  ApplyReport,
  ConfigOverviewSnapshot,
  SnapshotFileReport,
  Tunable,
  TuningProfile,
  TuningSnapshot,
} from './model';

export function listTunables(): Promise<Tunable[]> {
  return callCommand<Tunable[]>('list_tunables');
}

export function tuningSnapshot(): Promise<TuningSnapshot> {
  return callCommand<TuningSnapshot>('tuning_snapshot');
}

export function tuningProfiles(): Promise<TuningProfile[]> {
  return callCommand<TuningProfile[]>('tuning_profiles');
}

export function applyProfile(profile: TuningProfile): Promise<ApplyReport> {
  return callCommand<ApplyReport>('apply_profile', { profile });
}

export function restoreSnapshot(snapshot: TuningSnapshot): Promise<ApplyReport> {
  return callCommand<ApplyReport>('restore_snapshot', { snapshot });
}

export function saveSnapshotFile(
  snapshot: TuningSnapshot,
  path: string,
): Promise<SnapshotFileReport> {
  return callCommand<SnapshotFileReport>('save_snapshot_file', { snapshot, path });
}

export function loadSnapshotFile(path: string): Promise<TuningSnapshot> {
  return callCommand<TuningSnapshot>('load_snapshot_file', { path });
}

export function getConfigOverview(): Promise<ConfigOverviewSnapshot> {
  return callCommand<ConfigOverviewSnapshot>('overview_snapshot');
}
