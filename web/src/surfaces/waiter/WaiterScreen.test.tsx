import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { jsonBody, mockFetch } from '../../test/fetch-mock';
import { WaiterScreen } from './WaiterScreen';

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('WaiterScreen', () => {
  it('creates a waiter draft order for a table', async () => {
    const fetchMock = mockFetch({
      'GET /api/v1/menu': () => ({
        status: 200,
        body: {
          categories: [{
            id: 'c-1',
            name: 'Drinks',
            position: 0,
            items: [{
              id: 'i-1',
              name: 'Tea',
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
          id: 'o-waiter',
          status: 'draft',
          subtotal_cents: 1250,
          tax_cents: 0,
          total_cents: 1250,
        },
      }),
    });

    render(<WaiterScreen />);
    await userEvent.type(await screen.findByLabelText('رقم الطاولة'), '12');
    await userEvent.click(screen.getByRole('button', { name: 'إضافة Tea إلى طلب النادل' }));
    await userEvent.click(screen.getByRole('button', { name: 'إرسال طلب الطاولة' }));

    await waitFor(() => {
      const postCall = fetchMock.mock.calls.find(
        ([url, init]) => String(url).endsWith('/orders') && init?.method === 'POST',
      );
      expect(postCall).toBeTruthy();
      expect(jsonBody(postCall?.[1] as RequestInit)).toMatchObject({
        lines: [{ itemId: 'i-1', quantity: 1 }],
      });
    });
    expect(await screen.findByText('تم إنشاء طلب الطاولة 12')).toBeTruthy();
  });
});
