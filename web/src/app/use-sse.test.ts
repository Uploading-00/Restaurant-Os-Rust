import { describe, expect, it, vi } from 'vitest';
import { QueryClient } from '@tanstack/react-query';
import { connectSse } from './use-sse';

class FakeEventSource {
  static instances: FakeEventSource[] = [];
  onmessage: ((event: MessageEvent) => void) | null = null;
  onerror: (() => void) | null = null;
  closed = false;
  constructor(public url: string, public init?: EventSourceInit) {
    FakeEventSource.instances.push(this);
  }
  close() {
    this.closed = true;
  }
  emit(data: unknown) {
    this.onmessage?.({ data: JSON.stringify(data) } as MessageEvent);
  }
  fail() {
    this.onerror?.();
  }
}

describe('connectSse', () => {
  it('invalidates queries on message and reconnects on error', async () => {
    vi.useFakeTimers();
    vi.stubGlobal('EventSource', FakeEventSource as unknown as typeof EventSource);
    FakeEventSource.instances = [];
    const queryClient = new QueryClient();
    const invalidate = vi.spyOn(queryClient, 'invalidateQueries').mockResolvedValue();

    const close = connectSse(queryClient, { url: '/api/v1/events', reconnectMs: 10 });
    expect(FakeEventSource.instances).toHaveLength(1);

    FakeEventSource.instances[0].emit({ type: 'order.created' });
    expect(invalidate).toHaveBeenCalledTimes(1);

    FakeEventSource.instances[0].fail();
    await vi.advanceTimersByTimeAsync(10);
    expect(FakeEventSource.instances).toHaveLength(2);

    close();
    vi.useRealTimers();
  });
});
