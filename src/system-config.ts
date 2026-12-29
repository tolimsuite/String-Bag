import { APP_LOGO, APP_NAME } from '@/constant';

export interface SystemBranding {
  name: string;
  logo: string;
}

export function getSystemBranding(): SystemBranding {
  return { name: APP_NAME, logo: APP_LOGO };
}
