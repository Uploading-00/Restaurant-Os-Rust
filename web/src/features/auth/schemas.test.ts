import { describe, expect, it } from 'vitest';
import {
  authEnvelopeSchema,
  setupPayloadSchema,
  setupFormSchema,
  toSetupRequest,
} from './schemas';

describe('auth schemas', () => {
  it('parses the Rust setup response (snake_case)', () => {
    const payload = setupPayloadSchema.parse({
      restaurant_id: 'r-1',
      branch_id: 'b-1',
      user_id: 'u-1',
    });
    expect(payload.restaurant_id).toBe('r-1');
  });

  it('parses the Rust auth envelope (camelCase user)', () => {
    const envelope = authEnvelopeSchema.parse({
      user: {
        id: 'u-1',
        displayName: 'Owner',
        email: null,
        branchId: 'b-1',
        deviceId: null,
        roles: ['owner'],
      },
      user_id: 'u-1',
      role: 'owner',
      restaurant_id: 'r-1',
      branch_id: 'b-1',
    });
    expect(envelope.user.roles).toEqual(['owner']);
    expect(envelope.restaurant_id).toBe('r-1');
  });

  it('rejects a broken auth envelope', () => {
    expect(() => authEnvelopeSchema.parse({ user: {} })).toThrow();
  });

  it('validates the setup form and converts to the Rust wire shape', () => {
    const form = setupFormSchema.parse({
      restaurantName: 'مطعم الأصيل',
      branchName: 'الفرع الرئيسي',
      ownerName: 'المالك',
      pin: '1234',
      email: '',
      password: '',
    });
    const wire = toSetupRequest(form);
    expect(wire).toEqual({
      restaurant_name: 'مطعم الأصيل',
      branch_name: 'الفرع الرئيسي',
      owner_name: 'المالك',
      pin: '1234',
    });
  });

  it('includes optional owner email/password when provided', () => {
    const form = setupFormSchema.parse({
      restaurantName: 'R',
      branchName: 'B',
      ownerName: 'O',
      pin: '123456',
      email: 'owner@example.com',
      password: 'longpassword1',
    });
    const wire = toSetupRequest(form);
    expect(wire.owner).toEqual({
      display_name: 'O',
      email: 'owner@example.com',
      password: 'longpassword1',
    });
  });

  it('rejects a pin that is not 4-8 digits', () => {
    expect(() => setupFormSchema.parse({
      restaurantName: 'R',
      branchName: 'B',
      ownerName: 'O',
      pin: '12a',
      email: '',
      password: '',
    })).toThrow();
  });
});
