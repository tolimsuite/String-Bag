import { LOCALE, LOCALE_STORAGE_KEY } from '@/constant';
import configEnUS from '@/modules/config/locales/en-US';
import configZhCN from '@/modules/config/locales/zh-CN';
import deviceEnUS from '@/modules/device/locales/en-US';
import deviceZhCN from '@/modules/device/locales/zh-CN';
import toolsEnUS from '@/modules/tools/locales/en-US';
import toolsZhCN from '@/modules/tools/locales/zh-CN';
import trafficEnUS from '@/modules/traffic/locales/en-US';
import trafficZhCN from '@/modules/traffic/locales/zh-CN';
import { useCallback, useSyncExternalStore } from 'react';

import enUS from './en-US/en-US';
import zhCN from './zh-CN/zh-CN';

export type Locale = (typeof LOCALE)[keyof typeof LOCALE];

const zhCNMessages = {
  ...zhCN,
  ...deviceZhCN,
  ...configZhCN,
  ...trafficZhCN,
  ...toolsZhCN,
};

export type MessageKey = keyof typeof zhCNMessages;

export type MessageParams = Record<string, string | number>;

const messages: Record<Locale, Record<MessageKey, string>> = {
  [LOCALE.ZH_CN]: zhCNMessages,
  [LOCALE.EN_US]: {
    ...enUS,
    ...deviceEnUS,
    ...configEnUS,
    ...trafficEnUS,
    ...toolsEnUS,
  },
};

function detectLocale(): Locale {
  if (typeof window === 'undefined') {
    return LOCALE.ZH_CN;
  }
  const saved = window.localStorage.getItem(LOCALE_STORAGE_KEY);
  if (saved === LOCALE.ZH_CN || saved === LOCALE.EN_US) {
    return saved;
  }
  return window.navigator.language.toLowerCase().startsWith('zh') ? LOCALE.ZH_CN : LOCALE.EN_US;
}

function interpolate(template: string, params?: MessageParams): string {
  if (!params) {
    return template;
  }
  return template.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
    name in params ? String(params[name]) : placeholder,
  );
}

let currentLocale: Locale = detectLocale();

const listeners = new Set<() => void>();

export function getLocale(): Locale {
  return currentLocale;
}

export function setLocale(locale: Locale): void {
  if (locale === currentLocale) {
    return;
  }
  currentLocale = locale;
  window.localStorage.setItem(LOCALE_STORAGE_KEY, locale);
  document.documentElement.lang = locale;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useLocale(): Locale {
  return useSyncExternalStore(subscribe, getLocale, getLocale);
}

export function useTranslation(): (key: MessageKey, params?: MessageParams) => string {
  const locale = useLocale();
  return useCallback(
    (key: MessageKey, params?: MessageParams) => interpolate(messages[locale][key], params),
    [locale],
  );
}
