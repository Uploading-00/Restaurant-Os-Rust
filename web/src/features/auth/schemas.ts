import { z } from 'zod';

/** Response of `POST /api/v1/setup` — Rust serializes it in snake_case. */
export const setupPayloadSchema = z.object({
  restaurant_id: z.string(),
  branch_id: z.string(),
  user_id: z.string(),
});
export type SetupPayload = z.infer<typeof setupPayloadSchema>;

/** `user` object inside the Rust AuthEnvelope (serde-renamed to camelCase). */
export const userSchema = z.object({
  id: z.string(),
  displayName: z.string(),
  email: z.string().nullable(),
  branchId: z.string(),
  deviceId: z.string().nullable(),
  roles: z.array(z.string()),
});
export type AuthUser = z.infer<typeof userSchema>;

/** Response of `/auth/pin`, `/auth/password` and `/auth/me`. */
export const authEnvelopeSchema = z.object({
  user: userSchema,
  user_id: z.string(),
  role: z.string(),
  restaurant_id: z.string(),
  branch_id: z.string(),
});
export type AuthEnvelope = z.infer<typeof authEnvelopeSchema>;

/** Response of `POST /auth/logout`. */
export const logoutResponseSchema = z.object({ status: z.string() });

const optionalEmail = z.union([z.email(), z.literal('')]);
const optionalPassword = z.union([z.string().min(8).max(72), z.literal('')]);

/** Client-side setup form (camelCase), validated before hitting the API. */
export const setupFormSchema = z.object({
  restaurantName: z.string().trim().min(1).max(120),
  branchName: z.string().trim().min(1).max(120),
  ownerName: z.string().trim().min(1).max(120),
  pin: z.string().regex(/^\d{4,8}$/),
  email: optionalEmail,
  password: optionalPassword,
});
export type SetupForm = z.infer<typeof setupFormSchema>;

/** Convert the camelCase form into the snake_case body the Rust API expects. */
export function toSetupRequest(form: SetupForm): {
  restaurant_name: string;
  branch_name: string;
  owner_name: string;
  pin: string;
  owner?: { display_name: string; email?: string; password?: string };
} {
  const request = {
    restaurant_name: form.restaurantName,
    branch_name: form.branchName,
    owner_name: form.ownerName,
    pin: form.pin,
  };
  if (form.email || form.password) {
    return {
      ...request,
      owner: {
        display_name: form.ownerName,
        ...(form.email ? { email: form.email } : {}),
        ...(form.password ? { password: form.password } : {}),
      },
    };
  }
  return request;
}
