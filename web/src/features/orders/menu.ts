import { z } from 'zod';
import { api } from '../../app/api-client';

export const menuItemSchema = z.object({
  id: z.string(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  price_cents: z.number().int().min(0),
  tax_rate_bps: z.number().int().min(0).max(10_000),
  available: z.boolean(),
  station_id: z.string().optional(),
});
export type MenuItem = z.infer<typeof menuItemSchema>;

export const menuCategorySchema = z.object({
  id: z.string(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  position: z.number().int(),
  items: z.array(menuItemSchema),
});
export type MenuCategory = z.infer<typeof menuCategorySchema>;

export const menuSchema = z.object({
  categories: z.array(menuCategorySchema),
});
export type Menu = z.infer<typeof menuSchema>;

export function listMenu(): Promise<Menu> {
  return api('/menu', menuSchema);
}
