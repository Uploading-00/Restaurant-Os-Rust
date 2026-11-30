import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '../../app/i18n';
import { addCartLine, cartSubtotalCents } from '../../features/cart/cart';
import type { CartLine } from '../../features/cart/schemas';
import { listMenu, type MenuCategory } from '../../features/orders/menu';
import { createOrder, listOrders, payOrder } from '../../features/orders/api';
import type { Order } from '../../features/orders/schemas';

export function PosScreen() {
  const { t } = useTranslation();
  const [categories, setCategories] = useState<MenuCategory[]>([]);
  const [cart, setCart] = useState<CartLine[]>([]);
  const [orders, setOrders] = useState<Order[]>([]);
  const [alert, setAlert] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    void Promise.all([listMenu(), listOrders()])
      .then(([menu, currentOrders]) => {
        setCategories(menu.categories);
        setOrders(currentOrders);
      })
      .catch((error: unknown) => {
        setAlert(error instanceof Error ? error.message : 'تعذر تحميل POS');
      })
      .finally(() => setLoading(false));
  }, []);

  function addItem(item: { id: string; name: string; price_cents: number }) {
    setCart((lines) =>
      addCartLine(lines, {
        itemId: item.id,
        name: item.name,
        priceCents: item.price_cents,
      }),
    );
  }

  function removeOne(itemId: string) {
    setCart((lines) =>
      lines
        .map((line) =>
          line.itemId === itemId ? { ...line, quantity: line.quantity - 1 } : line,
        )
        .filter((line) => line.quantity > 0),
    );
  }

  async function submitOrder() {
    if (cart.length === 0) return;
    setBusy(true);
    setAlert(null);
    try {
      const order = await createOrder(
        cart.map((line) => ({ itemId: line.itemId, quantity: line.quantity })),
      );
      setOrders((rows) => [order, ...rows]);
      setCart([]);
      setAlert(`تم إنشاء الطلب ${order.id}`);
    } catch (error) {
      setAlert(error instanceof Error ? error.message : 'تعذر إنشاء الطلب');
    } finally {
      setBusy(false);
    }
  }

  async function pay(orderId: string) {
    setBusy(true);
    setAlert(null);
    try {
      const updated = await payOrder(orderId);
      setOrders((rows) =>
        rows.map((order) => (order.id === updated.id ? { ...order, status: updated.status } : order)),
      );
    } catch (error) {
      setAlert(error instanceof Error ? error.message : 'تعذر الدفع');
    } finally {
      setBusy(false);
    }
  }

  const subtotal = cartSubtotalCents(cart);

  return (
    <main className="mx-auto flex min-h-screen max-w-6xl flex-col gap-4 p-6" dir="rtl">
      <header>
        <h1 className="text-2xl font-bold">{t('pos.title')}</h1>
      </header>

      {alert ? (
        <p role="alert" className="rounded border p-2 text-sm">
          {alert}
        </p>
      ) : null}

      {loading ? <p>{t('pos.loading')}</p> : null}

      <div className="grid grid-cols-1 gap-4 md:grid-cols-[1fr_320px]">
        <section className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3" aria-label={t('pos.menu')}>
          {categories.flatMap((category) =>
            category.items.map((item) => (
              <button
                key={item.id}
                type="button"
                disabled={!item.available || busy}
                aria-label={`إضافة ${item.name} إلى السلة`}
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

        <aside className="flex flex-col gap-3 rounded border p-4" aria-label="السلة">
          <h2 className="font-bold">{t('pos.cart')}</h2>
          {cart.length === 0 ? <p className="text-sm opacity-70">{t('pos.emptyCart')}</p> : null}
          {cart.map((line) => (
            <div key={line.itemId} className="flex items-center justify-between gap-2 text-sm">
              <span>{line.name}</span>
              <span>{t('pos.quantity')} {line.quantity}</span>
              <button
                type="button"
                aria-label={`إزالة واحدة من ${line.name}`}
                className="rounded border px-2"
                onClick={() => removeOne(line.itemId)}
              >
                -
              </button>
            </div>
          ))}
          <p className="font-semibold">{t('pos.subtotal')} {(subtotal / 100).toFixed(2)}</p>
          <button
            type="button"
            disabled={cart.length === 0 || busy}
            className="rounded bg-blue-600 p-2 font-semibold text-white disabled:opacity-50"
            onClick={() => void submitOrder()}
          >
            {t('pos.createOrder')}
          </button>
        </aside>
      </div>

      <section className="flex flex-col gap-2" aria-label="الطلبات">
        <h2 className="font-bold">{t('pos.orders')}</h2>
        {orders.map((order) => (
          <div key={order.id} className="flex items-center justify-between rounded border p-2 text-sm">
            <span>{order.id}</span>
            <span>{order.status}</span>
            <span>{(order.total_cents / 100).toFixed(2)}</span>
            {order.status === 'ready' ? (
              <button
                type="button"
                disabled={busy}
                className="rounded border px-2 py-1"
                onClick={() => void pay(order.id)}
              >
                {t('pos.pay')}
              </button>
            ) : null}
          </div>
        ))}
      </section>
    </main>
  );
}
