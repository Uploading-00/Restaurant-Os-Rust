import { FormEvent, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router';
import { applyHtmlDirection, i18n } from '../../app/i18n';
import { setupFormSchema } from '../../features/auth/schemas';
import { setupRestaurant } from '../../features/auth/session';

export function SetupScreen() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [restaurantName, setRestaurantName] = useState('');
  const [branchName, setBranchName] = useState('');
  const [ownerName, setOwnerName] = useState('');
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
    const parsed = setupFormSchema.safeParse({
      restaurantName,
      branchName,
      ownerName,
      pin,
      email,
      password,
    });
    if (!parsed.success) {
      setAlert(t('errors.invalidPin'));
      return;
    }
    setBusy(true);
    try {
      await setupRestaurant(parsed.data);
      navigate('/login');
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
    <main className="mx-auto flex min-h-screen max-w-md flex-col justify-center gap-6 p-6">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-bold">{t('setup.title')}</h1>
        <div className="flex gap-2 text-sm">
          <button type="button" className="rounded border px-2 py-1" onClick={() => switchLanguage('ar')}>
            العربية
          </button>
          <button type="button" className="rounded border px-2 py-1" onClick={() => switchLanguage('fr')}>
            Français
          </button>
        </div>
      </div>
      <p className="text-sm opacity-70">{t('setup.subtitle')}</p>

      {alert ? (
        <p role="alert" className="rounded border border-red-400 bg-red-50 p-2 text-sm text-red-700">
          {alert}
        </p>
      ) : null}

      <form className="flex flex-col gap-3" onSubmit={handleSubmit}>
        <label className="flex flex-col gap-1 text-sm">
          <span>{t('setup.restaurantName')}</span>
          <input
            className="rounded border p-2"
            value={restaurantName}
            onChange={(event) => setRestaurantName(event.target.value)}
            aria-label={t('setup.restaurantName')}
            required
          />
        </label>
        <label className="flex flex-col gap-1 text-sm">
          <span>{t('setup.branchName')}</span>
          <input
            className="rounded border p-2"
            value={branchName}
            onChange={(event) => setBranchName(event.target.value)}
            aria-label={t('setup.branchName')}
            required
          />
        </label>
        <label className="flex flex-col gap-1 text-sm">
          <span>{t('setup.ownerName')}</span>
          <input
            className="rounded border p-2"
            value={ownerName}
            onChange={(event) => setOwnerName(event.target.value)}
            aria-label={t('setup.ownerName')}
            required
          />
        </label>
        <label className="flex flex-col gap-1 text-sm">
          <span>{t('setup.pin')}</span>
          <input
            className="rounded border p-2"
            value={pin}
            onChange={(event) => setPin(event.target.value)}
            aria-label={t('setup.pin')}
            inputMode="numeric"
            autoComplete="off"
            maxLength={8}
            required
          />
        </label>
        <label className="flex flex-col gap-1 text-sm">
          <span>{t('setup.email')}</span>
          <input
            className="rounded border p-2"
            value={email}
            onChange={(event) => setEmail(event.target.value)}
            aria-label={t('setup.email')}
            type="email"
          />
        </label>
        <label className="flex flex-col gap-1 text-sm">
          <span>{t('setup.password')}</span>
          <input
            className="rounded border p-2"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            aria-label={t('setup.password')}
            type="password"
            minLength={8}
          />
        </label>
        <button
          type="submit"
          className="rounded bg-blue-600 p-2 font-semibold text-white disabled:opacity-50"
          disabled={busy}
        >
          {busy ? t('common.working') : t('setup.submit')}
        </button>
      </form>
    </main>
  );
}
