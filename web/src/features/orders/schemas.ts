import { z } from 'zod';

export const orderLineSchema = z.object({
  itemId: z.string(),
  quantity: z.number().int().min(1),
});
export type OrderLineInput = z.infer<typeof orderLineSchema>;

export const orderSchema = z.object({
  id: z.string(),
  status: z.string(),
  subtotal_cents: z.number().int(),
  tax_cents: z.number().int(),
  total_cents: z.number().int(),
});
export type Order = z.infer<typeof orderSchema>;

export const orderListSchema = z.array(orderSchema);

export const orderStatusSchema = z.object({
  id: z.string(),
  status: z.string(),
});
export type OrderStatus = z.infer<typeof orderStatusSchema>;
