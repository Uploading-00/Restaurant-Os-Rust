import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '../../app/i18n';
import { addCartLine, cartSubtotalCents } from '../../features/cart/cart';
import type { CartLine } from '../../features/cart/schemas';
import { createOrder, listOrders } from '../../features/orders/api';
import { listMenu, type MenuCategory } from '../../features/orders/menu';
import type { Order } from '../../features/orders/schemas';

export function WaiterScreen() {
  const { t } = useTranslation();
  const [categories, setCategories] = useState<MenuCategory[]>([]);
  const [orders, setOrders] = useState<Order[]>([]);
  const [cart, setCart] = useState<CartLine[]>([]);
  const [tableNumber, setTableNumber] = useState('');
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [alert, setAlert] = useState<string | null>(null);

  useEffect(() => {
    void Promise.all([listMenu(), listOrders()])
      .then(([menu, currentOrders]) => {
        setCategories(menu.categories);
        setOrders(currentOrders);
      })
      .catch((error: unknown) => {
        setAlert(error instanceof Error ? error.message : t('errors.generic'));
      })
      .finally(() => setLoading(false));
  }, [t]);

  function addItem(item: { id: string; name: string; price_cents: number }) {
    setCart((lines) =>
      addCartLine(lines, {
        itemId: item.id,
        name: item.name,
        priceCents: item.price_cents,
      }),
    );
  }

  async function submitTableOrder() {
    if (cart.length === 0) return;
    setBusy(true);
    setAlert(null);
    try {
      const order = await createOrder(
        cart.map((line) => ({ itemId: line.itemId, quantity: line.quantity })),
      );
      setOrders((rows) => [order, ...rows]);
      setCart([]);
      setAlert(`تم إنشاء طلب الطاولة ${tableNumber || '-'}`);
    } catch (error) {
      setAlert(error instanceof Error ? error.message : t('errors.generic'));
    } finally {
      setBusy(false);
    }
  }

  const subtotal = cartSubtotalCents(cart);

  return (
    <main className="mx-auto flex min-h-screen max-w-5xl flex-col gap-4 p-6" dir="rtl">
      <header>
        <h1 className="text-2xl font-bold">{t('waiter.title')}</h1>
      </header>

      {alert ? (
        <p role="alert" className="rounded border p-2 text-sm">
          {alert}
        </p>
      ) : null}

      {loading ? <p>{t('waiter.loading')}</p> : null}

      <label className="flex max-w-xs flex-col gap-1 text-sm">
        <span>{t('waiter.tableNumber')}</span>
        <input
          className="rounded border p-2"
          value={tableNumber}
          onChange={(event) => setTableNumber(event.target.value)}
          aria-label="رقم الطاولة"
        />
      </label>

      <div className="grid grid-cols-1 gap-4 md:grid-cols-[1fr_320px]">
        <section className="grid gap-3 sm:grid-cols-2" aria-label={t('waiter.menu')}>
          {categories.flatMap((category) =>
            category.items.map((item) => (
              <button
                key={item.id}
                type="button"
                disabled={!item.available || busy}
                aria-label={`إضافة ${item.name} إلى طلب النادل`}
                className="rounded border p-4 text-right disabled:opacity-50"
                onClick={() => addItem(item)}
              >
                <span className="block font-semibold">{item.name}</span>
                {item.name_ar ? <span className="block text-sm opacity-70">{item.name_ar}</span> : null}
                <span className="block">{(item.price_cents / 100).toFixed(2)}</span>
              </button>
            )),
          )}
        </section>

        <aside className="flex flex-col gap-3 rounded border p-4" aria-label={t('waiter.cart')}>
          <h2 className="font-bold">{t('waiter.cart')}</h2>
          {cart.length === 0 ? <p className="text-sm opacity-70">{t('waiter.emptyCart')}</p> : null}
          {cart.map((line) => (
            <div key={line.itemId} className="flex justify-between gap-2 text-sm">
              <span>{line.name}</span>
              <span>{line.quantity}</span>
            </div>
          ))}
          <p className="font-semibold">{t('waiter.subtotal')} {(subtotal / 100).toFixed(2)}</p>
          <button
            type="button"
            disabled={cart.length === 0 || busy}
            className="rounded bg-blue-600 p-2 font-semibold text-white disabled:opacity-50"
            onClick={() => void submitTableOrder()}
          >
            {t('waiter.submit')}
          </button>
        </aside>
      </div>

      <section className="flex flex-col gap-2" aria-label={t('waiter.orders')}>
        <h2 className="font-bold">{t('waiter.orders')}</h2>
        {orders.map((order) => (
          <div key={order.id} className="flex justify-between rounded border p-2 text-sm">
            <span>{order.id}</span>
            <span>{order.status}</span>
            <span>{(order.total_cents / 100).toFixed(2)}</span>
          </div>
        ))}
      </section>
    </main>
  );
}
