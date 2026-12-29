import { callCommand } from '@/requests';

import type { SystemInfo } from './model';

export function getSystemInfo(): Promise<SystemInfo> {
  return callCommand<SystemInfo>('system_info');
}
