import { useEffect } from 'react';
import type { QueryClient } from '@tanstack/react-query';

export interface SseOptions {
  url?: string;
  onEvent?: (event: MessageEvent) => void;
  reconnectMs?: number;
}

export function connectSse(queryClient: QueryClient, options: SseOptions = {}) {
  const url = options.url ?? '/api/v1/events';
  const reconnectMs = options.reconnectMs ?? 1000;
  let closed = false;
  let source: EventSource | null = null;
  let timer: ReturnType<typeof setTimeout> | null = null;

  const open = () => {
    if (closed) return;
    source = new EventSource(url, { withCredentials: true });
    source.onmessage = (event) => {
      options.onEvent?.(event);
      void queryClient.invalidateQueries();
    };
    source.onerror = () => {
      source?.close();
      source = null;
      if (!closed) timer = setTimeout(open, reconnectMs);
    };
  };

  open();
  return () => {
    closed = true;
    if (timer) clearTimeout(timer);
    source?.close();
  };
}

export function useSse(queryClient: QueryClient, options?: SseOptions) {
  useEffect(() => connectSse(queryClient, options), [queryClient, options?.url, options?.reconnectMs]);
}
