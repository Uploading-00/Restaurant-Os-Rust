import { z } from 'zod';

export const cartLineSchema = z.object({
  itemId: z.string(),
  name: z.string(),
  priceCents: z.number().int().min(0),
  quantity: z.number().int().min(1),
});

export type CartLine = z.infer<typeof cartLineSchema>;
