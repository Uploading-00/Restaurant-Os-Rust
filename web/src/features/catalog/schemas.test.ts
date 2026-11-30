import { describe, expect, it } from 'vitest';
import {
  bpsToTaxPercent,
  categoryFormSchema,
  categoryListSchema,
  categorySchema,
  itemFormSchema,
  itemListSchema,
  itemSchema,
  stationFormSchema,
  stationListSchema,
  stationSchema,
  taxPercentToBps,
  toCategoryCreateRequest,
  toItemAvailabilityPatch,
  toItemCreateRequest,
  toItemUpdateRequest,
  toStationCreateRequest,
} from './schemas';

const fullCategory = {
  id: 'c-1',
  name: 'Drinks',
  name_ar: 'مشروبات',
  name_fr: 'Boissons',
  position: 2,
  archived: false,
};

const minimalCategory = { id: 'c-2', name: 'Food', position: 0, archived: false };

const fullStation = {
  id: 's-1',
  name: 'Grill',
  name_ar: 'مشوى',
  archived: false,
};

const fullItem = {
  id: 'i-1',
  category_id: 'c-1',
  name: 'Tea',
  name_ar: 'شاي',
  name_fr: 'Thé',
  price_cents: 1250,
  tax_rate_bps: 2000,
  station_id: 's-1',
  available: true,
  archived: false,
};

describe('server row schemas', () => {
  it('parses a category with and without bilingual names', () => {
    expect(categorySchema.parse(fullCategory)).toMatchObject({ id: 'c-1', position: 2 });
    const minimal = categorySchema.parse(minimalCategory);
    expect(minimal.name_ar).toBeUndefined();
    expect(minimal.name_fr).toBeUndefined();
  });

  it('parses the category list payload', () => {
    const rows = categoryListSchema.parse([fullCategory, minimalCategory]);
    expect(rows).toHaveLength(2);
  });

  it('parses a station row', () => {
    const station = stationSchema.parse(fullStation);
    expect(station.name_ar).toBe('مشوى');
    expect(station.name_fr).toBeUndefined();
    expect(stationListSchema.parse([fullStation])).toHaveLength(1);
  });

  it('parses an item row with every 0010 field', () => {
    const item = itemSchema.parse(fullItem);
    expect(item.price_cents).toBe(1250);
    expect(item.tax_rate_bps).toBe(2000);
    expect(item.station_id).toBe('s-1');
    expect(item.available).toBe(true);
    expect(itemListSchema.parse([fullItem])).toHaveLength(1);
  });

  it('rejects an item whose tax_rate_bps is out of range', () => {
    expect(() => itemSchema.parse({ ...fullItem, tax_rate_bps: 10001 })).toThrow();
    expect(() => itemSchema.parse({ ...fullItem, tax_rate_bps: -1 })).toThrow();
  });

  it('rejects a negative price', () => {
    expect(() => itemSchema.parse({ ...fullItem, price_cents: -5 })).toThrow();
  });

  it('rejects a non-integer position', () => {
    expect(() => categorySchema.parse({ ...fullCategory, position: 1.5 })).toThrow();
  });
});

describe('form schemas', () => {
  it('rejects a blank category name', () => {
    expect(categoryFormSchema.safeParse({ name: '   ' }).success).toBe(false);
  });

  it('accepts a minimal category form and defaults position to 0', () => {
    const form = categoryFormSchema.parse({ name: 'Drinks' });
    expect(form.position).toBe(0);
    expect(form.nameAr).toBe('');
  });

  it('rejects a negative position', () => {
    expect(categoryFormSchema.safeParse({ name: 'X', position: -1 }).success).toBe(false);
  });

  it('validates item tax percent between 0 and 100', () => {
    const base = { name: 'Tea', priceCents: 1000 };
    expect(itemFormSchema.safeParse({ ...base, taxRatePct: 100 }).success).toBe(true);
    expect(itemFormSchema.safeParse({ ...base, taxRatePct: 100.5 }).success).toBe(false);
    expect(itemFormSchema.safeParse({ ...base, taxRatePct: -1 }).success).toBe(false);
  });

  it('rejects a negative item price', () => {
    expect(itemFormSchema.safeParse({ name: 'Tea', priceCents: -1 }).success).toBe(false);
  });

  it('validates a station form', () => {
    expect(stationFormSchema.safeParse({ name: '' }).success).toBe(false);
    expect(stationFormSchema.safeParse({ name: 'Grill' }).success).toBe(true);
  });
});

describe('tax percent helpers', () => {
  it('converts percent to bps and back', () => {
    expect(taxPercentToBps(20)).toBe(2000);
    expect(taxPercentToBps(12.5)).toBe(1250);
    expect(taxPercentToBps(7.35)).toBe(735);
    expect(bpsToTaxPercent(2000)).toBe(20);
    expect(bpsToTaxPercent(1250)).toBe(12.5);
  });
});

describe('request mappers (snake_case contract)', () => {
  it('maps a category form to the create body and omits empty names', () => {
    const body = toCategoryCreateRequest(
      categoryFormSchema.parse({ name: 'Drinks', nameAr: 'مشروبات', position: 3 }),
    );
    expect(body).toEqual({ name: 'Drinks', name_ar: 'مشروبات', position: 3 });
  });

  it('maps a station form to the create body', () => {
    const body = toStationCreateRequest(stationFormSchema.parse({ name: 'Grill', nameFr: 'Gril' }));
    expect(body).toEqual({ name: 'Grill', name_fr: 'Gril' });
  });

  it('maps an item form to the create body with ids and tax bps', () => {
    const body = toItemCreateRequest(
      itemFormSchema.parse({
        name: 'Tea',
        priceCents: 1250,
        taxRatePct: 14,
        categoryId: 'c-1',
        stationId: 's-1',
      }),
    );
    expect(body).toEqual({
      name: 'Tea',
      price_cents: 1250,
      tax_rate_bps: 1400,
      category_id: 'c-1',
      station_id: 's-1',
      available: true,
    });
  });

  it('omits category/station ids when the form leaves them empty', () => {
    const body = toItemCreateRequest(itemFormSchema.parse({ name: 'Water', priceCents: 500 }));
    expect(body).not.toHaveProperty('category_id');
    expect(body).not.toHaveProperty('station_id');
    expect(body).toEqual({ name: 'Water', price_cents: 500, tax_rate_bps: 0, available: true });
  });

  it('builds the availability-only patch', () => {
    expect(toItemAvailabilityPatch(false)).toEqual({ available: false });
    expect(toItemAvailabilityPatch(true)).toEqual({ available: true });
  });

  it('maps a full item edit patch', () => {
    const body = toItemUpdateRequest(
      itemFormSchema.parse({
        name: 'Green Tea',
        nameAr: 'شاي أخضر',
        priceCents: 1500,
        taxRatePct: 10,
        categoryId: 'c-1',
        stationId: 's-1',
        available: false,
      }),
    );
    expect(body).toEqual({
      name: 'Green Tea',
      name_ar: 'شاي أخضر',
      price_cents: 1500,
      tax_rate_bps: 1000,
      category_id: 'c-1',
      station_id: 's-1',
      available: false,
    });
  });
});
