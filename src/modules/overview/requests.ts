import { callCommand } from '@/requests';

import type {
  AccelerationInfo,
  CongestionDemo,
  NestExtendedReport,
  OverviewSnapshot,
  QueenExtendedReport,
  TrochilusXtcpReport,
  Tunable,
  TuningProfile,
} from './model';

export function getOverviewSnapshot(): Promise<OverviewSnapshot> {
  return callCommand<OverviewSnapshot>('overview_snapshot');
}

export function startAcceleration(): Promise<AccelerationInfo> {
  return callCommand<AccelerationInfo>('start_acceleration');
}

export function elevateAcceleration(): Promise<AccelerationInfo> {
  return callCommand<AccelerationInfo>('elevate_acceleration');
}

export function stopAcceleration(): Promise<AccelerationInfo> {
  return callCommand<AccelerationInfo>('stop_acceleration');
}

export function getTunables(): Promise<Tunable[]> {
  return callCommand<Tunable[]>('list_tunables');
}

export function getTuningProfiles(): Promise<TuningProfile[]> {
  return callCommand<TuningProfile[]>('tuning_profiles');
}

export function getNestExtended(): Promise<NestExtendedReport> {
  return callCommand<NestExtendedReport>('nest_extended');
}

export function getTrochilusXtcp(): Promise<TrochilusXtcpReport> {
  return callCommand<TrochilusXtcpReport>('trochilus_xtcp');
}

export function getQueenExtended(): Promise<QueenExtendedReport> {
  return callCommand<QueenExtendedReport>('queen_extended');
}

export function getCongestionDemo(): Promise<CongestionDemo[]> {
  return callCommand<CongestionDemo[]>('queen_congestion_demo');
}
