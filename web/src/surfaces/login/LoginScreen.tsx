import { FormEvent, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router';
import { applyHtmlDirection, i18n } from '../../app/i18n';
import { homeForRole, loginWithPassword, loginWithPin } from '../../features/auth/session';

type LoginMode = 'pin' | 'password';

export function LoginScreen() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [mode, setMode] = useState<LoginMode>('pin');
  const [pin, setPin] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [alert, setAlert] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    applyHtmlDirection(i18n.language);
  }, [i18n.language]);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setAlert(null);
    if (mode === 'pin' && !/^\d{4,8}$/.test(pin)) {
      setAlert(t('errors.invalidPin'));
      return;
    }
    setBusy(true);
    try {
      const envelope =
        mode === 'pin'
          ? await loginWithPin(pin)
          : await loginWithPassword(email, password);
      const primaryRole = envelope.user.roles[0] ?? envelope.role;
      navigate(homeForRole(primaryRole));
    } catch (error) {
      setAlert(error instanceof Error ? error.message : t('errors.generic'));
    } finally {
      setBusy(false);
    }
  }

  function switchLanguage(language: 'ar' | 'fr') {
    void i18n.changeLanguage(language);
    applyHtmlDirection(language);
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-6 p-6">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-bold">{t('login.title')}</h1>
        <div className="flex gap-2 text-sm">
          <button type="button" className="rounded border px-2 py-1" onClick={() => switchLanguage('ar')}>
            العربية
          </button>
          <button type="button" className="rounded border px-2 py-1" onClick={() => switchLanguage('fr')}>
            Français
          </button>
        </div>
      </div>
      <p className="text-sm opacity-70">{t('login.subtitle')}</p>

      {alert ? (
        <p role="alert" className="rounded border border-red-400 bg-red-50 p-2 text-sm text-red-700">
          {alert}
        </p>
      ) : null}

      <form className="flex flex-col gap-3" onSubmit={handleSubmit}>
        {mode === 'pin' ? (
          <label className="flex flex-col gap-1 text-sm">
            <span>{t('login.pin')}</span>
            <input
              className="rounded border p-2 text-center text-xl tracking-widest"
              value={pin}
              onChange={(event) => setPin(event.target.value)}
              aria-label={t('login.pin')}
              inputMode="numeric"
              autoComplete="off"
              maxLength={8}
              required
            />
          </label>
        ) : (
          <>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('login.email')}</span>
              <input
                className="rounded border p-2"
                value={email}
                onChange={(event) => setEmail(event.target.value)}
                aria-label={t('login.email')}
                type="email"
                required
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('login.password')}</span>
              <input
                className="rounded border p-2"
                value={password}
                onChange={(event) => setPassword(event.target.value)}
                aria-label={t('login.password')}
                type="password"
                minLength={8}
                required
              />
            </label>
          </>
        )}
        <button
          type="submit"
          className="rounded bg-blue-600 p-2 font-semibold text-white disabled:opacity-50"
          disabled={busy}
        >
          {busy ? t('common.working') : t('login.submit')}
        </button>
      </form>

      <button
        type="button"
        className="text-sm text-blue-700 underline"
        onClick={() => {
          setAlert(null);
          setMode(mode === 'pin' ? 'password' : 'pin');
        }}
      >
        {mode === 'pin' ? t('login.switchToPassword') : t('login.switchToPin')}
      </button>
    </main>
  );
}
