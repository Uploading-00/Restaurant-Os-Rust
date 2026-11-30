import type { ZodType } from 'zod';
import { ApiError } from './api-error';

const API_PREFIX = '/api/v1';

function toApiError(status: number, value: unknown): ApiError {
  if (
    value &&
    typeof value === 'object' &&
    'error' in value &&
    value.error &&
    typeof value.error === 'object'
  ) {
    const error = value.error as { code?: unknown; message?: unknown; details?: unknown };
    return new ApiError(status, {
      code: typeof error.code === 'string' ? error.code : 'UNKNOWN',
      message: typeof error.message === 'string' ? error.message : 'Request failed',
      details: error.details,
    });
  }
  // Rust `ApiError` serializes as `{ "error": "<message>" }` (flat string).
  if (value && typeof value === 'object' && 'error' in value && typeof value.error === 'string') {
    return new ApiError(status, { code: 'UNKNOWN', message: value.error, details: value });
  }
  return new ApiError(status, { code: 'UNKNOWN', message: 'Request failed', details: value });
}

export async function api<T>(path: string, schema: ZodType<T>, init?: RequestInit): Promise<T> {
  const headers = new Headers(init?.headers);
  if (init?.body && !headers.has('Content-Type')) headers.set('Content-Type', 'application/json');
  const response = await fetch(`${API_PREFIX}${path}`, {
    credentials: 'same-origin',
    ...init,
    headers,
  });

  const text = await response.text();
  const value = text ? (JSON.parse(text) as unknown) : null;
  if (!response.ok) throw toApiError(response.status, value);
  return schema.parse(value);
}
