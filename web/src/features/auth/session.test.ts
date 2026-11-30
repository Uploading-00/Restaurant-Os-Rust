import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError } from '../../app/api-error';
import { homeForRole, loginWithPin, loginWithPassword, logout, setupRestaurant, fetchMe } from './session';
import { jsonBody, mockFetch, okAuthEnvelope } from '../../test/fetch-mock';

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('auth session features', () => {
  it('posts the setup request to /api/v1/setup in the Rust wire shape', async () => {
    const fetchMock = mockFetch({
      'POST /api/v1/setup': () => ({
        status: 200,
        body: { restaurant_id: 'r-1', branch_id: 'b-1', user_id: 'u-1' },
      }),
    });
    const result = await setupRestaurant({
      restaurantName: 'مطعم',
      branchName: 'فرع',
      ownerName: 'مالك',
      pin: '1234',
      email: '',
      password: '',
    });
    expect(result.restaurant_id).toBe('r-1');
    expect(fetchMock).toHaveBeenCalledTimes(1);
    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe('/api/v1/setup');
    expect(jsonBody(init)).toEqual({
      restaurant_name: 'مطعم',
      branch_name: 'فرع',
      owner_name: 'مالك',
      pin: '1234',
    });
  });

  it('logs in with pin via /api/v1/auth/pin and parses the envelope', async () => {
    mockFetch({
      'POST /api/v1/auth/pin': () => ({ status: 200, body: okAuthEnvelope(['cashier']) }),
    });
    const envelope = await loginWithPin('4321');
    expect(envelope.user.roles).toEqual(['cashier']);
  });

  it('logs in with email/password via /api/v1/auth/password', async () => {
    const fetchMock = mockFetch({
      'POST /api/v1/auth/password': () => ({ status: 200, body: okAuthEnvelope(['owner']) }),
    });
    const envelope = await loginWithPassword('owner@example.com', 'longpassword1');
    expect(envelope.role).toBe('owner');
    const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(jsonBody(init)).toEqual({ email: 'owner@example.com', password: 'longpassword1' });
  });

  it('raises ApiError with the server message on rejected login', async () => {
    mockFetch({
      'POST /api/v1/auth/pin': () => ({ status: 401, body: { error: 'authentication required' } }),
    });
    const error = await loginWithPin('0000').catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect((error as ApiError).status).toBe(401);
  });

  it('fetches /auth/me and posts /auth/logout', async () => {
    mockFetch({
      'GET /api/v1/auth/me': () => ({ status: 200, body: okAuthEnvelope(['owner']) }),
      'POST /api/v1/auth/logout': () => ({ status: 200, body: { status: 'ok' } }),
    });
    const me = await fetchMe();
    expect(me.user.displayName).toBe('Owner');
    await expect(logout()).resolves.toEqual({ status: 'ok' });
  });

  it('maps each role to its home route', () => {
    expect(homeForRole('owner')).toBe('/admin');
    expect(homeForRole('global_manager')).toBe('/admin');
    expect(homeForRole('branch_manager')).toBe('/admin');
    expect(homeForRole('cashier')).toBe('/pos');
    expect(homeForRole('waiter')).toBe('/waiter');
    expect(homeForRole('kitchen')).toBe('/kds');
    expect(homeForRole('unknown_role')).toBe('/');
  });
});
