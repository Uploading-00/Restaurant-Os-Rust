import { render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { RouterProvider, createMemoryRouter } from 'react-router';
import { mockFetch } from '../test/fetch-mock';
import { routes } from './router';

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('app router', () => {
  it('renders the admin catalog console at /admin', async () => {
    mockFetch({
      'GET /api/v1/catalog/categories': () => ({ status: 200, body: [] }),
      'GET /api/v1/catalog/stations': () => ({ status: 200, body: [] }),
      'GET /api/v1/catalog/items': () => ({ status: 200, body: [] }),
    });
    const router = createMemoryRouter(routes, { initialEntries: ['/admin'] });
    render(<RouterProvider router={router} />);
    expect(await screen.findByText('لوحة الإدارة')).toBeTruthy();
  });

  it('exposes /catalog as an alias of the admin console', async () => {
    mockFetch({
      'GET /api/v1/catalog/categories': () => ({ status: 200, body: [] }),
      'GET /api/v1/catalog/stations': () => ({ status: 200, body: [] }),
      'GET /api/v1/catalog/items': () => ({ status: 200, body: [] }),
    });
    const router = createMemoryRouter(routes, { initialEntries: ['/catalog'] });
    render(<RouterProvider router={router} />);
    expect(await screen.findByText('لوحة الإدارة')).toBeTruthy();
  });

  it('renders the POS screen at /pos', async () => {
    mockFetch({
      'GET /api/v1/menu': () => ({ status: 200, body: { categories: [] } }),
      'GET /api/v1/orders': () => ({ status: 200, body: [] }),
    });
    const router = createMemoryRouter(routes, { initialEntries: ['/pos'] });
    render(<RouterProvider router={router} />);
    expect(await screen.findByText('نقطة البيع')).toBeTruthy();
  });

  it('renders the waiter screen at /waiter', async () => {
    mockFetch({
      'GET /api/v1/menu': () => ({ status: 200, body: { categories: [] } }),
      'GET /api/v1/orders': () => ({ status: 200, body: [] }),
    });
    const router = createMemoryRouter(routes, { initialEntries: ['/waiter'] });
    render(<RouterProvider router={router} />);
    expect(await screen.findByText('شاشة النادل')).toBeTruthy();
  });

  it('keeps the root placeholder', async () => {
    const router = createMemoryRouter(routes, { initialEntries: ['/'] });
    render(<RouterProvider router={router} />);
    expect(await screen.findByText('Restaurant OS (Rust)')).toBeTruthy();
  });
});
