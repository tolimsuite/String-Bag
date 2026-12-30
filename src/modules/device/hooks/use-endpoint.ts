import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import { useCallback, useEffect, useState } from 'react';

import {
  endpointRecentEvents,
  endpointStatus,
  type EndpointEvent,
  type EndpointStatus,
} from '../shared';

export interface EndpointStatusController {
  status: EndpointStatus | null;
  connected: boolean;
  loading: boolean;
  error: string | null;
  refresh: () => Promise<EndpointStatus | null>;
  updateStatus: (status: EndpointStatus) => void;
}

export function useEndpointStatus(intervalMs = 2500): EndpointStatusController {
  const [status, setStatus] = useState<EndpointStatus | null>(null);
  const [connected, setConnected] = useState(false);
  const [loading, setLoading] = useState(() => isTauriRuntime());
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async (): Promise<EndpointStatus | null> => {
    if (!isTauriRuntime()) {
      setStatus(null);
      setConnected(false);
      setLoading(false);
      setError(null);
      return null;
    }
    try {
      const next = await endpointStatus();
      setStatus(next);
      setConnected(true);
      setError(null);
      return next;
    } catch (cause) {
      setConnected(false);
      setError(getErrorMessage(cause));
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setStatus(null);
      setConnected(false);
      setLoading(false);
      setError(null);
      return undefined;
    }
    let cancelled = false;
    let timer: number | undefined;
    const tick = async () => {
      try {
        const next = await endpointStatus();
        if (cancelled) {
          return;
        }
        setStatus(next);
        setConnected(true);
        setError(null);
      } catch (cause) {
        if (cancelled) {
          return;
        }
        setConnected(false);
        setError(getErrorMessage(cause));
      } finally {
        if (!cancelled) {
          setLoading(false);
          timer = window.setTimeout(() => void tick(), intervalMs);
        }
      }
    };
    void tick();
    return () => {
      cancelled = true;
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
    };
  }, [intervalMs]);

  const updateStatus = useCallback((next: EndpointStatus) => {
    setStatus(next);
    setConnected(true);
    setError(null);
  }, []);

  return { status, connected, loading, error, refresh, updateStatus };
}

export interface EndpointEventsController {
  events: EndpointEvent[];
  loading: boolean;
  error: string | null;
  refresh: () => Promise<EndpointEvent[]>;
}

export function useEndpointEvents(
  limit = 200,
  intervalMs = 2500,
): EndpointEventsController {
  const [events, setEvents] = useState<EndpointEvent[]>([]);
  const [loading, setLoading] = useState(() => isTauriRuntime());
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async (): Promise<EndpointEvent[]> => {
    if (!isTauriRuntime()) {
      setEvents([]);
      setLoading(false);
      setError(null);
      return [];
    }
    try {
      const next = await endpointRecentEvents(limit);
      setEvents(next);
      setError(null);
      return next;
    } catch (cause) {
      setError(getErrorMessage(cause));
      return [];
    } finally {
      setLoading(false);
    }
  }, [limit]);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setEvents([]);
      setLoading(false);
      setError(null);
      return undefined;
    }
    let cancelled = false;
    let timer: number | undefined;
    const tick = async () => {
      try {
        const next = await endpointRecentEvents(limit);
        if (cancelled) {
          return;
        }
        setEvents(next);
        setError(null);
      } catch (cause) {
        if (cancelled) {
          return;
        }
        setError(getErrorMessage(cause));
      } finally {
        if (!cancelled) {
          setLoading(false);
          timer = window.setTimeout(() => void tick(), intervalMs);
        }
      }
    };
    void tick();
    return () => {
      cancelled = true;
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
    };
  }, [intervalMs, limit]);

  return { events, loading, error, refresh };
}
