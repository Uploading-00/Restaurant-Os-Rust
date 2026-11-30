import { vi } from 'vitest';

export type FetchHandler = (url: string, init?: RequestInit) => { status: number; body: unknown };

/**
 * Stub global fetch with a route table keyed by `"METHOD /path"`.
 * Paths are matched without origin and without query string.
 */
export function mockFetch(handlers: Record<string, FetchHandler>): ReturnType<typeof vi.fn> {
  const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const url =
      typeof input === 'string'
        ? input
        : input instanceof URL
          ? input.toString()
          : input.url;
    const path = url.replace(/^https?:\/\/[^/]+/, '').split('?')[0];
    const method = (init?.method ?? 'GET').toUpperCase();
    const handler = handlers[`${method} ${path}`];
    if (!handler) throw new Error(`Unhandled fetch: ${method} ${path}`);
    const { status, body } = handler(url, init);
    return new Response(JSON.stringify(body), {
      status,
      headers: { 'Content-Type': 'application/json' },
    });
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

export function jsonBody(init?: RequestInit): Record<string, unknown> {
  if (!init?.body) throw new Error('request has no body');
  return JSON.parse(String(init.body)) as Record<string, unknown>;
}

export function okAuthEnvelope(roles: string[] = ['owner']) {
  return {
    user: {
      id: 'u-1',
      displayName: 'Owner',
      email: null,
      branchId: 'b-1',
      deviceId: null,
      roles,
    },
    user_id: 'u-1',
    role: roles[0] ?? '',
    restaurant_id: 'r-1',
    branch_id: 'b-1',
  };
}
