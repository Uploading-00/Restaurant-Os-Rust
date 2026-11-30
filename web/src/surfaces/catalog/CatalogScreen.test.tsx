import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { jsonBody, mockFetch } from '../../test/fetch-mock';
import { CatalogScreen } from './CatalogScreen';

const category = { id: 'c-1', name: 'Drinks', name_ar: 'مشروبات', position: 1, archived: false };
const station = { id: 's-1', name: 'Grill', name_ar: 'مشوى', archived: false };
const item = {
  id: 'i-1',
  category_id: 'c-1',
  name: 'Tea',
  name_ar: 'شاي',
  price_cents: 1250,
  tax_rate_bps: 2000,
  station_id: 's-1',
  available: true,
  archived: false,
};

function mockCatalogFetch(
  overrides: Record<string, (url: string, init?: RequestInit) => { status: number; body: unknown }> = {},
) {
  return mockFetch({
    'GET /api/v1/catalog/categories': () => ({ status: 200, body: [category] }),
    'GET /api/v1/catalog/stations': () => ({ status: 200, body: [station] }),
    'GET /api/v1/catalog/items': () => ({ status: 200, body: [item] }),
    'GET /api/v1/catalog/modifier-groups': () => ({ status: 200, body: [] }),
    'GET /api/v1/catalog/combos': () => ({ status: 200, body: [] }),
    ...overrides,
  });
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('CatalogScreen', () => {
  it('loads the catalog and shows the three tabs with categories first', async () => {
    mockCatalogFetch();
    render(<CatalogScreen />);
    expect(await screen.findByText('Drinks')).toBeTruthy();
    expect(screen.getByRole('tab', { name: 'الأقسام' })).toBeTruthy();
    expect(screen.getByRole('tab', { name: 'محطات المطبخ' })).toBeTruthy();
    expect(screen.getByRole('tab', { name: 'الأصناف' })).toBeTruthy();
    expect(screen.queryByText('Tea')).toBeNull();
  });

  it('shows items with price, tax percent and availability toggle', async () => {
    mockCatalogFetch();
    render(<CatalogScreen />);
    await screen.findByText('Drinks');
    await userEvent.click(screen.getByRole('tab', { name: 'الأصناف' }));
    expect(await screen.findByText('Tea')).toBeTruthy();
    expect(screen.getByText('12.50')).toBeTruthy();
    expect(screen.getByText('20%')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'تغيير التوفر Tea' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'أرشفة Tea' })).toBeTruthy();
  });

  it('creates a category through the form and appends the row', async () => {
    const fetchMock = mockCatalogFetch({
      'POST /api/v1/catalog/categories': () => ({
        status: 201,
        body: { ...category, id: 'c-2', name: 'الحلويات', position: 0 },
      }),
    });
    render(<CatalogScreen />);
    await screen.findByText('Drinks');

    await userEvent.type(screen.getByLabelText('الاسم'), 'الحلويات');
    await userEvent.click(screen.getByRole('button', { name: 'إضافة قسم' }));

    expect(await screen.findByText('الحلويات')).toBeTruthy();
    const postCall = fetchMock.mock.calls.find(
      ([url, init]) => String(url).endsWith('/catalog/categories') && init?.method === 'POST',
    );
    expect(postCall).toBeTruthy();
    expect(jsonBody(postCall?.[1] as RequestInit)).toEqual({
      name: 'الحلويات',
      position: 0,
    });
  });

  it('archives a category through DELETE and removes the row', async () => {
    mockCatalogFetch({
      'DELETE /api/v1/catalog/categories/c-1': () => ({
        status: 200,
        body: { ...category, archived: true },
      }),
    });
    render(<CatalogScreen />);
    await screen.findByText('Drinks');

    await userEvent.click(screen.getByRole('button', { name: 'أرشفة Drinks' }));
    await waitFor(() => {
      expect(screen.queryByText('Drinks')).toBeNull();
    });
  });

  it('toggles item availability with a minimal PATCH', async () => {
    const fetchMock = mockCatalogFetch({
      'PATCH /api/v1/catalog/items/i-1': () => ({
        status: 200,
        body: { ...item, available: false },
      }),
    });
    render(<CatalogScreen />);
    await screen.findByText('Drinks');
    await userEvent.click(screen.getByRole('tab', { name: 'الأصناف' }));
    await screen.findByText('Tea');

    await userEvent.click(screen.getByRole('button', { name: 'تغيير التوفر Tea' }));

    await waitFor(() => {
      expect(screen.getByText('غير متاح')).toBeTruthy();
    });
    const patchCall = fetchMock.mock.calls.find(
      ([url, init]) => String(url).endsWith('/catalog/items/i-1') && init?.method === 'PATCH',
    );
    expect(patchCall).toBeTruthy();
    expect(jsonBody(patchCall?.[1] as RequestInit)).toEqual({ available: false });
  });

  it('edits an item through the item editor and replaces the row', async () => {
    const fetchMock = mockCatalogFetch({
      'PATCH /api/v1/catalog/items/i-1': () => ({
        status: 200,
        body: {
          ...item,
          name: 'Green Tea',
          name_ar: 'شاي أخضر',
          price_cents: 1500,
          tax_rate_bps: 1000,
          available: false,
        },
      }),
    });
    render(<CatalogScreen />);
    await screen.findByText('Drinks');
    await userEvent.click(screen.getByRole('tab', { name: 'الأصناف' }));
    await screen.findByText('Tea');

    await userEvent.click(screen.getByRole('button', { name: 'تعديل Tea' }));
    const nameInput = screen.getByRole('textbox', { name: 'تحرير الاسم Tea' });
    await userEvent.clear(nameInput);
    await userEvent.type(nameInput, 'Green Tea');
    await userEvent.clear(screen.getByRole('spinbutton', { name: 'تحرير السعر Tea' }));
    await userEvent.type(screen.getByRole('spinbutton', { name: 'تحرير السعر Tea' }), '1500');
    await userEvent.clear(screen.getByRole('spinbutton', { name: 'تحرير الضريبة Tea' }));
    await userEvent.type(screen.getByRole('spinbutton', { name: 'تحرير الضريبة Tea' }), '10');
    await userEvent.click(screen.getByRole('checkbox', { name: 'تحرير التوفر Tea' }));
    await userEvent.click(screen.getByRole('button', { name: 'حفظ Tea' }));

    const patchCall = await waitFor(() =>
      fetchMock.mock.calls.find(
        ([url, init]) => String(url).endsWith('/catalog/items/i-1') && init?.method === 'PATCH',
      ),
    );
    expect(patchCall).toBeTruthy();
    expect(jsonBody(patchCall?.[1] as RequestInit)).toEqual({
      name: 'Green Tea',
      name_ar: 'شاي',
      price_cents: 1500,
      tax_rate_bps: 1000,
      available: false,
      category_id: 'c-1',
      station_id: 's-1',
    });
    expect(await screen.findByText('Green Tea')).toBeTruthy();
  });

  it('creates a combo with an item line', async () => {
    const fetchMock = mockCatalogFetch({
      'GET /api/v1/catalog/combos': () => ({ status: 200, body: [] }),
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
    render(<CatalogScreen />);
    await screen.findByText('Drinks');

    await userEvent.click(screen.getByRole('tab', { name: 'الكومبوهات' }));
    await userEvent.type(screen.getByLabelText('اسم الكومبو'), 'Tea Meal');
    await userEvent.clear(screen.getByLabelText('سعر الكومبو'));
    await userEvent.type(screen.getByLabelText('سعر الكومبو'), '2500');
    await userEvent.clear(screen.getByLabelText('ضريبة الكومبو'));
    await userEvent.type(screen.getByLabelText('ضريبة الكومبو'), '10');
    await userEvent.selectOptions(screen.getByLabelText('صنف الكومبو'), 'i-1');
    await userEvent.click(screen.getByRole('button', { name: 'إضافة كومبو' }));

    await waitFor(() => {
      const postCall = fetchMock.mock.calls.find(
        ([url, init]) => String(url).endsWith('/catalog/combos') && init?.method === 'POST',
      );
      expect(postCall).toBeTruthy();
    });
    const postCall = fetchMock.mock.calls.find(
      ([url, init]) => String(url).endsWith('/catalog/combos') && init?.method === 'POST',
    );
    expect(postCall).toBeTruthy();
    expect(jsonBody(postCall?.[1] as RequestInit)).toEqual({
      name: 'Tea Meal',
      price_cents: 2500,
      tax_rate_bps: 1000,
      available: true,
      items: [{ item_id: 'i-1', quantity: 1 }],
    });
    expect(await screen.findByText('Tea Meal')).toBeTruthy();
  });

  it('creates a modifier group from the modifiers tab', async () => {
    const fetchMock = mockCatalogFetch({
      'GET /api/v1/catalog/modifier-groups': () => ({
        status: 200,
        body: [],
      }),
      'POST /api/v1/catalog/modifier-groups': () => ({
        status: 201,
        body: {
          id: 'g-1',
          name: 'Milk',
          name_ar: 'حليب',
          min_select: 1,
          max_select: 2,
          required: true,
          position: 0,
          archived: false,
          options: [],
        },
      }),
    });
    render(<CatalogScreen />);
    await screen.findByText('Drinks');

    await userEvent.click(screen.getByRole('tab', { name: 'الإضافات' }));
    await userEvent.type(screen.getByLabelText('اسم مجموعة الإضافة'), 'Milk');
    await userEvent.clear(screen.getByLabelText('الحد الأدنى للاختيار'));
    await userEvent.type(screen.getByLabelText('الحد الأدنى للاختيار'), '1');
    await userEvent.clear(screen.getByLabelText('الحد الأعلى للاختيار'));
    await userEvent.type(screen.getByLabelText('الحد الأعلى للاختيار'), '2');
    await userEvent.click(screen.getByRole('button', { name: 'إضافة مجموعة إضافات' }));

    expect(await screen.findByText('Milk')).toBeTruthy();
    const postCall = fetchMock.mock.calls.find(
      ([url, init]) => String(url).endsWith('/catalog/modifier-groups') && init?.method === 'POST',
    );
    expect(postCall).toBeTruthy();
    expect(jsonBody(postCall?.[1] as RequestInit)).toEqual({
      name: 'Milk',
      min_select: 1,
      max_select: 2,
      position: 0,
    });
  });

  it('shows an alert when the server rejects a duplicate name with 409', async () => {
    mockCatalogFetch({
      'POST /api/v1/catalog/categories': () => ({
        status: 409,
        body: { error: 'conflict: category name already used in this branch' },
      }),
    });
    render(<CatalogScreen />);
    await screen.findByText('Drinks');

    await userEvent.type(screen.getByLabelText('الاسم'), 'Drinks');
    await userEvent.click(screen.getByRole('button', { name: 'إضافة قسم' }));

    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toContain('conflict');
  });
});
