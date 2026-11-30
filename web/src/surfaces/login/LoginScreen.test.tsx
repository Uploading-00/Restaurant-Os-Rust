import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { i18n } from '../../app/i18n';
import { LoginScreen } from './LoginScreen';
import { jsonBody, mockFetch, okAuthEnvelope } from '../../test/fetch-mock';

beforeEach(async () => {
  await i18n.changeLanguage('ar');
  document.documentElement.lang = 'ar';
  document.documentElement.dir = 'rtl';
});

function renderLogin() {
  return render(
    <MemoryRouter initialEntries={['/login']}>
      <Routes>
        <Route path="/login" element={<LoginScreen />} />
        <Route path="/admin" element={<div>HOME_ADMIN</div>} />
        <Route path="/pos" element={<div>HOME_POS</div>} />
        <Route path="/waiter" element={<div>HOME_WAITER</div>} />
        <Route path="/kds" element={<div>HOME_KDS</div>} />
      </Routes>
    </MemoryRouter>,
  );
}

describe('LoginScreen', () => {
  it('renders the pin login form in Arabic with both language toggles', async () => {
    renderLogin();
    expect(await screen.findByRole('heading', { name: 'تسجيل الدخول' })).toBeTruthy();
    expect(screen.getByLabelText('رمز الدخول (PIN)')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'الدخول' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'الدخول بالبريد وكلمة المرور' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Français' })).toBeTruthy();
  });

  it('navigates a cashier to /pos after pin login', async () => {
    const user = userEvent.setup();
    const fetchMock = mockFetch({
      'POST /api/v1/auth/pin': () => ({ status: 200, body: okAuthEnvelope(['cashier']) }),
    });
    renderLogin();
    await user.type(await screen.findByLabelText('رمز الدخول (PIN)'), '4321');
    await user.click(screen.getByRole('button', { name: 'الدخول' }));

    expect(await screen.findByText('HOME_POS')).toBeTruthy();
    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe('/api/v1/auth/pin');
    expect(jsonBody(init)).toEqual({ pin: '4321' });
  });

  it('navigates an owner to /admin after pin login', async () => {
    const user = userEvent.setup();
    mockFetch({
      'POST /api/v1/auth/pin': () => ({ status: 200, body: okAuthEnvelope(['owner']) }),
    });
    renderLogin();
    await user.type(await screen.findByLabelText('رمز الدخول (PIN)'), '1111');
    await user.click(screen.getByRole('button', { name: 'الدخول' }));
    expect(await screen.findByText('HOME_ADMIN')).toBeTruthy();
  });

  it('supports email + password login mode', async () => {
    const user = userEvent.setup();
    const fetchMock = mockFetch({
      'POST /api/v1/auth/password': () => ({ status: 200, body: okAuthEnvelope(['owner']) }),
    });
    renderLogin();
    await user.click(await screen.findByRole('button', { name: 'الدخول بالبريد وكلمة المرور' }));

    await user.type(await screen.findByLabelText('البريد الإلكتروني'), 'owner@example.com');
    await user.type(screen.getByLabelText('كلمة المرور'), 'longpassword1');
    await user.click(screen.getByRole('button', { name: 'الدخول' }));

    expect(await screen.findByText('HOME_ADMIN')).toBeTruthy();
    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe('/api/v1/auth/password');
    expect(jsonBody(init)).toEqual({ email: 'owner@example.com', password: 'longpassword1' });
  });

  it('shows an error alert when the server rejects the pin', async () => {
    const user = userEvent.setup();
    const fetchMock = mockFetch({
      'POST /api/v1/auth/pin': () => ({ status: 401, body: { error: 'authentication required' } }),
    });
    renderLogin();
    await user.type(await screen.findByLabelText('رمز الدخول (PIN)'), '9999');
    await user.click(screen.getByRole('button', { name: 'الدخول' }));
    expect(await screen.findByRole('alert')).toBeTruthy();
    expect(screen.queryByText('HOME_ADMIN')).toBeNull();
    expect(fetchMock).toHaveBeenCalledTimes(1);
  });

  it('switches the interface to French and back', async () => {
    const user = userEvent.setup();
    renderLogin();
    await user.click(await screen.findByRole('button', { name: 'Français' }));
    expect(await screen.findByRole('heading', { name: 'Connexion' })).toBeTruthy();
    expect(document.documentElement.lang).toBe('fr');
    await user.click(screen.getByRole('button', { name: 'العربية' }));
    expect(await screen.findByRole('heading', { name: 'تسجيل الدخول' })).toBeTruthy();
    expect(document.documentElement.lang).toBe('ar');
    expect(document.documentElement.dir).toBe('rtl');
  });
});
