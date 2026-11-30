import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { RouterProvider, createMemoryRouter } from 'react-router';

describe('web scaffold', () => {
  it('renders a placeholder route', async () => {
    const router = createMemoryRouter([{ path: '/', element: <div>Rust web</div> }], {
      initialEntries: ['/'],
    });
    render(<RouterProvider router={router} />);
    expect(await screen.findByText('Rust web')).toBeTruthy();
  });
});
