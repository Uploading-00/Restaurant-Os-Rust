import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { i18n } from '../../app/i18n';
import { SetupScreen } from './SetupScreen';
import { jsonBody, mockFetch } from '../../test/fetch-mock';

beforeEach(async () => {
  await i18n.changeLanguage('ar');
});

describe('SetupScreen', () => {
  it('renders the setup form in Arabic with a language toggle', async () => {
    render(
      <MemoryRouter initialEntries={['/setup']}>
        <Routes>
          <Route path="/setup" element={<SetupScreen />} />
        </Routes>
      </MemoryRouter>,
    );
    expect(await screen.findByRole('heading', { name: 'إعداد المطعم' })).toBeTruthy();
    expect(screen.getByLabelText('اسم المطعم')).toBeTruthy();
    expect(screen.getByLabelText('اسم الفرع')).toBeTruthy();
    expect(screen.getByLabelText('اسم المالك')).toBeTruthy();
    expect(screen.getByLabelText('رمز الدخول (PIN)')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Français' })).toBeTruthy();
  });

  it('switches the interface to French', async () => {
    const user = userEvent.setup();
    render(
      <MemoryRouter initialEntries={['/setup']}>
        <Routes>
          <Route path="/setup" element={<SetupScreen />} />
        </Routes>
      </MemoryRouter>,
    );
    await user.click(await screen.findByRole('button', { name: 'Français' }));
    expect(await screen.findByRole('heading', { name: 'Configuration du restaurant' })).toBeTruthy();
    expect(document.documentElement.lang).toBe('fr');
    expect(document.documentElement.dir).toBe('ltr');
  });

  it('submits the form to /api/v1/setup and redirects to /login', async () => {
    const user = userEvent.setup();
    const fetchMock = mockFetch({
      'POST /api/v1/setup': () => ({
        status: 200,
        body: { restaurant_id: 'r-1', branch_id: 'b-1', user_id: 'u-1' },
      }),
    });
    render(
      <MemoryRouter initialEntries={['/setup']}>
        <Routes>
          <Route path="/setup" element={<SetupScreen />} />
          <Route path="/login" element={<div>LOGIN_PAGE</div>} />
        </Routes>
      </MemoryRouter>,
    );
    await user.type(await screen.findByLabelText('اسم المطعم'), 'مطعم الأصيل');
    await user.type(screen.getByLabelText('اسم الفرع'), 'الفرع الرئيسي');
    await user.type(screen.getByLabelText('اسم المالك'), 'صاحب المطعم');
    await user.type(screen.getByLabelText('رمز الدخول (PIN)'), '1234');
    await user.click(screen.getByRole('button', { name: 'إنشاء الحساب' }));

    expect(await screen.findByText('LOGIN_PAGE')).toBeTruthy();
    expect(fetchMock).toHaveBeenCalledTimes(1);
    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe('/api/v1/setup');
    expect(jsonBody(init)).toEqual({
      restaurant_name: 'مطعم الأصيل',
      branch_name: 'الفرع الرئيسي',
      owner_name: 'صاحب المطعم',
      pin: '1234',
    });
  });

  it('rejects an invalid pin client-side without any network call', async () => {
    const user = userEvent.setup();
    const fetchMock = mockFetch({});
    render(
      <MemoryRouter initialEntries={['/setup']}>
        <Routes>
          <Route path="/setup" element={<SetupScreen />} />
        </Routes>
      </MemoryRouter>,
    );
    await user.type(await screen.findByLabelText('اسم المطعم'), 'مطعم');
    await user.type(screen.getByLabelText('اسم الفرع'), 'فرع');
    await user.type(screen.getByLabelText('اسم المالك'), 'مالك');
    await user.type(screen.getByLabelText('رمز الدخول (PIN)'), '12');
    await user.click(screen.getByRole('button', { name: 'إنشاء الحساب' }));
    expect(await screen.findByRole('alert')).toBeTruthy();
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('shows a server error when the restaurant already exists (409)', async () => {
    const user = userEvent.setup();
    mockFetch({
      'POST /api/v1/setup': () => ({ status: 409, body: { error: 'conflict: already set up' } }),
    });
    render(
      <MemoryRouter initialEntries={['/setup']}>
        <Routes>
          <Route path="/setup" element={<SetupScreen />} />
        </Routes>
      </MemoryRouter>,
    );
    await user.type(await screen.findByLabelText('اسم المطعم'), 'مطعم');
    await user.type(screen.getByLabelText('اسم الفرع'), 'فرع');
    await user.type(screen.getByLabelText('اسم المالك'), 'مالك');
    await user.type(screen.getByLabelText('رمز الدخول (PIN)'), '1234');
    await user.click(screen.getByRole('button', { name: 'إنشاء الحساب' }));
    expect(await screen.findByRole('alert')).toBeTruthy();
  });
});
