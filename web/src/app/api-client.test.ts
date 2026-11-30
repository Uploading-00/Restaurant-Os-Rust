import { afterEach, describe, expect, it, vi } from 'vitest';
import { z } from 'zod';
import { api } from './api-client';
import { ApiError } from './api-error';

afterEach(() => {
  vi.restoreAllMocks();
});

describe('api', () => {
  it('prefixes /api/v1 and parses valid responses', async () => {
    const fetchMock = vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      new Response(JSON.stringify({ status: 'ok' }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      }),
    );

    const result = await api('/health', z.object({ status: z.string() }));

    expect(result).toEqual({ status: 'ok' });
    expect(fetchMock.mock.calls[0]?.[0]).toBe('/api/v1/health');
  });

  it('throws ApiError for server errors', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      new Response(JSON.stringify({ error: { code: 'FORBIDDEN', message: 'No' } }), {
        status: 403,
        headers: { 'Content-Type': 'application/json' },
      }),
    );

    await expect(api('/x', z.any())).rejects.toMatchObject({
      name: 'ApiError',
      status: 403,
      code: 'FORBIDDEN',
      message: 'No',
    } satisfies Partial<ApiError>);
  });

  it('throws when Zod validation fails', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      new Response(JSON.stringify({ status: 1 }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      }),
    );

    await expect(api('/health', z.object({ status: z.string() }))).rejects.toThrow();
  });
});
