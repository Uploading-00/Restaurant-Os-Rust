import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { jsonBody, mockFetch } from '../../test/fetch-mock';
import { PosScreen } from './PosScreen';

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('PosScreen', () => {
  it('adds an available menu item to the cart and creates an order', async () => {
    const fetchMock = mockFetch({
      'GET /api/v1/menu': () => ({
        status: 200,
        body: {
          categories: [{
            id: 'c-1',
            name: 'Drinks',
            name_ar: 'مشروبات',
            position: 0,
            items: [{
              id: 'i-1',
              name: 'Tea',
              name_ar: 'شاي',
              price_cents: 1250,
              tax_rate_bps: 0,
              available: true,
            }],
          }],
        },
      }),
      'GET /api/v1/orders': () => ({ status: 200, body: [] }),
      'POST /api/v1/orders': () => ({
        status: 201,
        body: {
          id: 'o-1',
          status: 'draft',
          subtotal_cents: 2500,
          tax_cents: 0,
          total_cents: 2500,
        },
      }),
    });

    render(<PosScreen />);

    await userEvent.click(await screen.findByRole('button', { name: 'إضافة Tea إلى السلة' }));
    await userEvent.click(screen.getByRole('button', { name: 'إضافة Tea إلى السلة' }));
    expect(screen.getByText('الكمية 2')).toBeTruthy();

    await userEvent.click(screen.getByRole('button', { name: 'إنشاء الطلب' }));

    await waitFor(() => {
      const postCall = fetchMock.mock.calls.find(
        ([url, init]) => String(url).endsWith('/orders') && init?.method === 'POST',
      );
      expect(postCall).toBeTruthy();
      expect(jsonBody(postCall?.[1] as RequestInit)).toMatchObject({
        lines: [{ itemId: 'i-1', quantity: 2 }],
      });
    });
    expect(await screen.findByText('تم إنشاء الطلب o-1')).toBeTruthy();
  });

  it('does not add unavailable menu items', async () => {
    mockFetch({
      'GET /api/v1/menu': () => ({
        status: 200,
        body: {
          categories: [{
            id: 'c-1',
            name: 'Drinks',
            position: 0,
            items: [{
              id: 'i-2',
              name: 'Coffee',
              price_cents: 1000,
              tax_rate_bps: 0,
              available: false,
            }],
          }],
        },
      }),
      'GET /api/v1/orders': () => ({ status: 200, body: [] }),
    });

    render(<PosScreen />);
    const button = await screen.findByRole('button', { name: 'إضافة Coffee إلى السلة' });
    expect((button as HTMLButtonElement).disabled).toBe(true);
  });

  it('pays an order that is ready', async () => {
    const fetchMock = mockFetch({
      'GET /api/v1/menu': () => ({ status: 200, body: { categories: [] } }),
      'GET /api/v1/orders': () => ({
        status: 200,
        body: [{
          id: 'o-ready',
          status: 'ready',
          subtotal_cents: 1250,
          tax_cents: 0,
          total_cents: 1250,
        }],
      }),
      'POST /api/v1/orders/o-ready/pay': () => ({
        status: 200,
        body: { id: 'o-ready', status: 'paid' },
      }),
    });

    render(<PosScreen />);
    await userEvent.click(await screen.findByRole('button', { name: 'دفع' }));

    await waitFor(() => {
      expect(fetchMock.mock.calls.some(
        ([url, init]) =>
          String(url).endsWith('/orders/o-ready/pay') && init?.method === 'POST',
      )).toBe(true);
      expect(screen.queryByRole('button', { name: 'دفع' })).toBeNull();
    });
  });
});
