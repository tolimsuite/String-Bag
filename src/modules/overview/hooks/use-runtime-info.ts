import { useTranslation } from '@/locales';
import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import { useCallback, useEffect, useState } from 'react';

import type { RuntimeState } from '../model';
import { getSystemInfo } from '../requests';

export function useRuntimeInfo() {
  const t = useTranslation();
  const [state, setState] = useState<RuntimeState>({ status: 'loading' });

  const refresh = useCallback(async () => {
    if (!isTauriRuntime()) {
      setState({
        status: 'unavailable',
        message: t('pages.home.runtime.unavailable.browser'),
      });
      return;
    }
    setState({ status: 'loading' });
    try {
      const info = await getSystemInfo();
      setState({ status: 'ready', info });
    } catch (error) {
      setState({ status: 'unavailable', message: getErrorMessage(error) });
    }
  }, [t]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return { state, refresh };
}
