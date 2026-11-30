import { z } from 'zod';

/**
 * Rows returned by `/api/v1/catalog/*`. Rust serializes them in snake_case and
 * skips optional bilingual names when unset, so those keys are `optional`.
 */

export const categorySchema = z.object({
  id: z.string(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  position: z.number().int(),
  archived: z.boolean(),
});
export type Category = z.infer<typeof categorySchema>;
export const categoryListSchema = z.array(categorySchema);

export const stationSchema = z.object({
  id: z.string(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  archived: z.boolean(),
});
export type Station = z.infer<typeof stationSchema>;
export const stationListSchema = z.array(stationSchema);

export const itemSchema = z.object({
  id: z.string(),
  category_id: z.string().optional(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  price_cents: z.number().int().min(0),
  tax_rate_bps: z.number().int().min(0).max(10_000),
  station_id: z.string().optional(),
  available: z.boolean(),
  archived: z.boolean(),
});
export type Item = z.infer<typeof itemSchema>;
export const itemListSchema = z.array(itemSchema);

/**
 * Client-side forms (camelCase). Empty string means "unset" for the optional
 * bilingual names and the category/station selectors.
 */

const optionalName = z.string().max(120).default('');

export const categoryFormSchema = z.object({
  name: z.string().trim().min(1).max(120),
  nameAr: optionalName,
  nameFr: optionalName,
  position: z.number().int().min(0).default(0),
});
export type CategoryForm = z.infer<typeof categoryFormSchema>;

export const stationFormSchema = z.object({
  name: z.string().trim().min(1).max(120),
  nameAr: optionalName,
  nameFr: optionalName,
});
export type StationForm = z.infer<typeof stationFormSchema>;

export const itemFormSchema = z.object({
  name: z.string().trim().min(1).max(120),
  nameAr: optionalName,
  nameFr: optionalName,
  /** `''` means no category. */
  categoryId: z.string().default(''),
  priceCents: z.number().int().min(0),
  /** Percent with up to two decimals (0..100); sent to the API as bps. */
  taxRatePct: z.number().min(0).max(100).default(0),
  /** `''` means no station. */
  stationId: z.string().default(''),
  available: z.boolean().default(true),
});
export type ItemForm = z.infer<typeof itemFormSchema>;

/** Percent (0..100, two decimals) → basis points (0..10000). */
export function taxPercentToBps(percent: number): number {
  return Math.round(percent * 100);
}

/** Basis points (0..10000) → percent (0..100). */
export function bpsToTaxPercent(bps: number): number {
  return bps / 100;
}

/** Integer cents → "12.50". */
export function formatPriceCents(cents: number): string {
  return (cents / 100).toFixed(2);
}

/** Basis points → "20%" / "12.5%". */
export function formatTaxBps(bps: number): string {
  return `${bpsToTaxPercent(bps)}%`;
}

function optionalBilingual(nameAr: string, nameFr: string): { name_ar?: string; name_fr?: string } {
  return {
    ...(nameAr ? { name_ar: nameAr } : {}),
    ...(nameFr ? { name_fr: nameFr } : {}),
  };
}

/** Category form → `POST /catalog/categories` body. Reused for PATCH. */
export function toCategoryCreateRequest(form: CategoryForm): {
  name: string;
  name_ar?: string;
  name_fr?: string;
  position: number;
} {
  return {
    name: form.name,
    ...optionalBilingual(form.nameAr, form.nameFr),
    position: form.position,
  };
}

/** Station form → `POST /catalog/stations` body. Reused for PATCH. */
export function toStationCreateRequest(form: StationForm): {
  name: string;
  name_ar?: string;
  name_fr?: string;
} {
  return {
    name: form.name,
    ...optionalBilingual(form.nameAr, form.nameFr),
  };
}

/** Item form → `POST /catalog/items` body. */
export function toItemCreateRequest(form: ItemForm): {
  name: string;
  name_ar?: string;
  name_fr?: string;
  category_id?: string;
  price_cents: number;
  tax_rate_bps: number;
  station_id?: string;
  available: boolean;
} {
  return {
    name: form.name,
    ...optionalBilingual(form.nameAr, form.nameFr),
    ...(form.categoryId ? { category_id: form.categoryId } : {}),
    price_cents: form.priceCents,
    tax_rate_bps: taxPercentToBps(form.taxRatePct),
    ...(form.stationId ? { station_id: form.stationId } : {}),
    available: form.available,
  };
}

/** Item form → `PATCH /catalog/items/{id}` body. */
export function toItemUpdateRequest(form: ItemForm): {
  name: string;
  name_ar?: string | null;
  name_fr?: string | null;
  category_id?: string;
  price_cents: number;
  tax_rate_bps: number;
  station_id?: string | null;
  available: boolean;
} {
  return {
    name: form.name,
    ...(form.nameAr ? { name_ar: form.nameAr } : {}),
    ...(form.nameFr ? { name_fr: form.nameFr } : {}),
    ...(form.categoryId ? { category_id: form.categoryId } : {}),
    price_cents: form.priceCents,
    tax_rate_bps: taxPercentToBps(form.taxRatePct),
    ...(form.stationId ? { station_id: form.stationId } : {}),
    available: form.available,
  };
}

/** Availability-only patch used by the POS-facing toggle. */
export function toItemAvailabilityPatch(available: boolean): { available: boolean } {
  return { available };
}

export const modifierOptionSchema = z.object({
  id: z.string(),
  group_id: z.string(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  price_delta_cents: z.number().int().min(0),
  position: z.number().int(),
  available: z.boolean(),
  archived: z.boolean(),
});
export type ModifierOption = z.infer<typeof modifierOptionSchema>;

export const modifierGroupSchema = z.object({
  id: z.string(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  min_select: z.number().int().min(0),
  max_select: z.number().int().min(1).optional(),
  required: z.boolean(),
  position: z.number().int(),
  archived: z.boolean(),
  options: z.array(modifierOptionSchema),
});
export type ModifierGroup = z.infer<typeof modifierGroupSchema>;
export const modifierGroupListSchema = z.array(modifierGroupSchema);

export const modifierGroupFormSchema = z.object({
  name: z.string().trim().min(1).max(120),
  nameAr: z.string().max(120).default(''),
  nameFr: z.string().max(120).default(''),
  minSelect: z.number().int().min(0).default(0),
  maxSelect: z.number().int().min(1).optional(),
  position: z.number().int().min(0).default(0),
});
export type ModifierGroupForm = z.infer<typeof modifierGroupFormSchema>;

export function toModifierGroupCreateRequest(form: ModifierGroupForm): {
  name: string;
  name_ar?: string;
  name_fr?: string;
  min_select: number;
  max_select?: number;
  position: number;
} {
  return {
    name: form.name,
    ...optionalBilingual(form.nameAr, form.nameFr),
    min_select: form.minSelect,
    ...(form.maxSelect !== undefined ? { max_select: form.maxSelect } : {}),
    position: form.position,
  };
}

export const comboItemSchema = z.object({
  item_id: z.string(),
  name: z.string(),
  price_cents: z.number().int().min(0),
  quantity: z.number().int().min(1),
  position: z.number().int(),
});
export type ComboItem = z.infer<typeof comboItemSchema>;

export const comboSchema = z.object({
  id: z.string(),
  name: z.string(),
  name_ar: z.string().optional(),
  name_fr: z.string().optional(),
  price_cents: z.number().int().min(0),
  tax_rate_bps: z.number().int().min(0).max(10_000),
  available: z.boolean(),
  archived: z.boolean(),
  items: z.array(comboItemSchema),
});
export type Combo = z.infer<typeof comboSchema>;
export const comboListSchema = z.array(comboSchema);

export const comboFormSchema = z.object({
  name: z.string().trim().min(1).max(120),
  nameAr: z.string().max(120).default(''),
  nameFr: z.string().max(120).default(''),
  priceCents: z.number().int().min(0),
  taxRatePct: z.number().min(0).max(100).default(0),
  available: z.boolean().default(true),
  itemId: z.string().min(1),
  quantity: z.number().int().min(1).default(1),
});
export type ComboForm = z.infer<typeof comboFormSchema>;

export function toComboCreateRequest(form: ComboForm): {
  name: string;
  name_ar?: string;
  name_fr?: string;
  price_cents: number;
  tax_rate_bps: number;
  available: boolean;
  items: Array<{ item_id: string; quantity: number }>;
} {
  return {
    name: form.name,
    ...optionalBilingual(form.nameAr, form.nameFr),
    price_cents: form.priceCents,
    tax_rate_bps: taxPercentToBps(form.taxRatePct),
    available: form.available,
    items: [{ item_id: form.itemId, quantity: form.quantity }],
  };
}
