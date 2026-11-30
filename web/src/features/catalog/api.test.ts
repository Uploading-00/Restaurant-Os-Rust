import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError } from '../../app/api-error';
import { jsonBody, mockFetch } from '../../test/fetch-mock';
import {
  archiveCategory,
  archiveItem,
  archiveStation,
  createCategory,
  createCombo,
  createItem,
  createStation,
  listCategories,
  listItems,
  listStations,
  setItemAvailability,
  updateCategory,
  updateItem,
} from './api';
import { categoryFormSchema, comboFormSchema, itemFormSchema, stationFormSchema } from './schemas';

const category = { id: 'c-1', name: 'Drinks', name_ar: 'مشروبات', position: 1, archived: false };
const station = { id: 's-1', name: 'Grill', archived: false };
const item = {
  id: 'i-1',
  category_id: 'c-1',
  name: 'Tea',
  price_cents: 1250,
  tax_rate_bps: 2000,
  station_id: 's-1',
  available: true,
  archived: false,
};

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('catalog api client', () => {
  it('lists categories from GET /catalog/categories', async () => {
    mockFetch({ 'GET /api/v1/catalog/categories': () => ({ status: 200, body: [category] }) });
    const rows = await listCategories();
    expect(rows).toHaveLength(1);
    expect(rows[0]?.name).toBe('Drinks');
  });

  it('passes include_archived when requested', async () => {
    let seenUrl = '';
    mockFetch({
      'GET /api/v1/catalog/categories': (url) => {
        seenUrl = url;
        return { status: 200, body: [category, { ...category, id: 'c-9', archived: true }] };
      },
    });
    const rows = await listCategories(true);
    expect(seenUrl).toContain('include_archived=true');
    expect(rows).toHaveLength(2);
  });

  it('creates a category with a snake_case body and parses the 201 row', async () => {
    const fetchMock = mockFetch({
      'POST /api/v1/catalog/categories': () => ({ status: 201, body: category }),
    });
    const created = await createCategory(
      categoryFormSchema.parse({ name: 'Drinks', nameAr: 'مشروبات', position: 1 }),
    );
    expect(created.id).toBe('c-1');
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(jsonBody(fetchMock.mock.calls[0]?.[1])).toEqual({
      name: 'Drinks',
      name_ar: 'مشروبات',
      position: 1,
    });
  });

  it('updates a category through PATCH', async () => {
    const fetchMock = mockFetch({
      'PATCH /api/v1/catalog/categories/c-1': () => ({ status: 200, body: category }),
    });
    await updateCategory('c-1', categoryFormSchema.parse({ name: 'Drinks', position: 2 }));
    expect(jsonBody(fetchMock.mock.calls[0]?.[1])).toEqual({
      name: 'Drinks',
      position: 2,
    });
  });

  it('archives a category through DELETE', async () => {
    const fetchMock = mockFetch({
      'DELETE /api/v1/catalog/categories/c-1': () => ({
        status: 200,
        body: { ...category, archived: true },
      }),
    });
    const row = await archiveCategory('c-1');
    expect(fetchMock.mock.calls[0]?.[1]?.method).toBe('DELETE');
    expect(row.archived).toBe(true);
  });

  it('lists stations and items', async () => {
    mockFetch({
      'GET /api/v1/catalog/stations': () => ({ status: 200, body: [station] }),
      'GET /api/v1/catalog/items': () => ({ status: 200, body: [item] }),
    });
    expect(await listStations()).toHaveLength(1);
    const items = await listItems();
    expect(items).toHaveLength(1);
    expect(items[0]?.tax_rate_bps).toBe(2000);
  });

  it('creates a station and an item', async () => {
    const fetchMock = mockFetch({
      'POST /api/v1/catalog/stations': () => ({ status: 201, body: station }),
      'POST /api/v1/catalog/items': () => ({ status: 201, body: item }),
    });
    await createStation(stationFormSchema.parse({ name: 'Grill' }));
    expect(jsonBody(fetchMock.mock.calls[0]?.[1])).toEqual({ name: 'Grill' });

    await createItem(
      itemFormSchema.parse({
        name: 'Tea',
        priceCents: 1250,
        taxRatePct: 20,
        categoryId: 'c-1',
        stationId: 's-1',
      }),
    );
    expect(jsonBody(fetchMock.mock.calls[1]?.[1])).toEqual({
      name: 'Tea',
      price_cents: 1250,
      tax_rate_bps: 2000,
      category_id: 'c-1',
      station_id: 's-1',
      available: true,
    });
  });

  it('toggles item availability with a minimal PATCH', async () => {
    const fetchMock = mockFetch({
      'PATCH /api/v1/catalog/items/i-1': () => ({
        status: 200,
        body: { ...item, available: false },
      }),
    });
    const row = await setItemAvailability('i-1', false);
    expect(jsonBody(fetchMock.mock.calls[0]?.[1])).toEqual({ available: false });
    expect(row.available).toBe(false);
  });

  it('updates an item through a full PATCH', async () => {
    const fetchMock = mockFetch({
      'PATCH /api/v1/catalog/items/i-1': () => ({
        status: 200,
        body: { ...item, name: 'Green Tea', price_cents: 1500, tax_rate_bps: 1000 },
      }),
    });
    const row = await updateItem(
      'i-1',
      itemFormSchema.parse({
        name: 'Green Tea',
        nameAr: 'شاي أخضر',
        priceCents: 1500,
        taxRatePct: 10,
        categoryId: 'c-1',
        stationId: 's-1',
      }),
    );
    expect(row.name).toBe('Green Tea');
    expect(jsonBody(fetchMock.mock.calls[0]?.[1])).toEqual({
      name: 'Green Tea',
      name_ar: 'شاي أخضر',
      price_cents: 1500,
      tax_rate_bps: 1000,
      category_id: 'c-1',
      station_id: 's-1',
      available: true,
    });
  });

  it('archives stations and items through DELETE', async () => {
    mockFetch({
      'DELETE /api/v1/catalog/stations/s-1': () => ({
        status: 200,
        body: { ...station, archived: true },
      }),
      'DELETE /api/v1/catalog/items/i-1': () => ({
        status: 200,
        body: { ...item, archived: true, available: false },
      }),
    });
    expect((await archiveStation('s-1')).archived).toBe(true);
    expect((await archiveItem('i-1')).archived).toBe(true);
  });

  it('creates a combo through POST', async () => {
    const fetchMock = mockFetch({
      'POST /api/v1/catalog/combos': () => ({
        status: 201,
        body: {
          id: 'cb-1',
          name: 'Tea Meal',
          price_cents: 2500,
          tax_rate_bps: 1000,
          available: true,
          archived: false,
          items: [{ item_id: 'i-1', name: 'Tea', price_cents: 1250, quantity: 1, position: 0 }],
        },
      }),
    });
    const row = await createCombo(
      comboFormSchema.parse({
        name: 'Tea Meal',
        priceCents: 2500,
        taxRatePct: 10,
        available: true,
        itemId: 'i-1',
        quantity: 1,
      }),
    );
    expect(row.name).toBe('Tea Meal');
    expect(jsonBody(fetchMock.mock.calls[0]?.[1])).toEqual({
      name: 'Tea Meal',
      price_cents: 2500,
      tax_rate_bps: 1000,
      available: true,
      items: [{ item_id: 'i-1', quantity: 1 }],
    });
  });

  it('surfaces a 409 duplicate-name conflict as ApiError', async () => {
    mockFetch({
      'POST /api/v1/catalog/categories': () => ({
        status: 409,
        body: { error: 'conflict: category name already used in this branch' },
      }),
    });
    await expect(createCategory(categoryFormSchema.parse({ name: 'Drinks' }))).rejects.toMatchObject(
      { status: 409 },
    );
    await expect(
      createCategory(categoryFormSchema.parse({ name: 'Drinks' })),
    ).rejects.toBeInstanceOf(ApiError);
  });
});
