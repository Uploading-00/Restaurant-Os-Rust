import { api } from '../../app/api-client';
import {
  authEnvelopeSchema,
  logoutResponseSchema,
  setupFormSchema,
  setupPayloadSchema,
  type AuthEnvelope,
  type SetupForm,
  type SetupPayload,
} from './schemas';

/** One-time provisioning: creates the restaurant, branch and owner. */
export async function setupRestaurant(form: SetupForm): Promise<SetupPayload> {
  const request = setupFormSchema.parse(form);
  return api('/setup', setupPayloadSchema, {
    method: 'POST',
    body: JSON.stringify({
      restaurant_name: request.restaurantName,
      branch_name: request.branchName,
      owner_name: request.ownerName,
      pin: request.pin,
      ...(request.email || request.password
        ? {
            owner: {
              display_name: request.ownerName,
              ...(request.email ? { email: request.email } : {}),
              ...(request.password ? { password: request.password } : {}),
            },
          }
        : {}),
    }),
  });
}

/** PIN login (`POST /auth/pin`). */
export function loginWithPin(pin: string): Promise<AuthEnvelope> {
  return api('/auth/pin', authEnvelopeSchema, {
    method: 'POST',
    body: JSON.stringify({ pin }),
  });
}

/** Email + password login (`POST /auth/password`). */
export function loginWithPassword(email: string, password: string): Promise<AuthEnvelope> {
  return api('/auth/password', authEnvelopeSchema, {
    method: 'POST',
    body: JSON.stringify({ email, password }),
  });
}

/** Current session (`GET /auth/me`); rejects with 401 when logged out. */
export function fetchMe(): Promise<AuthEnvelope> {
  return api('/auth/me', authEnvelopeSchema);
}

/** End the session (`POST /auth/logout`). */
export function logout(): Promise<{ status: string }> {
  return api('/auth/logout', logoutResponseSchema, { method: 'POST' });
}

const ROLE_HOME: Record<string, string> = {
  owner: '/admin',
  global_manager: '/admin',
  branch_manager: '/admin',
  cashier: '/pos',
  waiter: '/waiter',
  kitchen: '/kds',
};

/** Landing route for a role; unknown roles fall back to `/`. */
export function homeForRole(role: string): string {
  return ROLE_HOME[role] ?? '/';
}
