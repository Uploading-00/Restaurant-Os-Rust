import { api } from '../../app/api-client';
import {
  orderListSchema,
  orderSchema,
  orderStatusSchema,
  type Order,
  type OrderLineInput,
  type OrderStatus,
} from './schemas';

export async function createOrder(lines: OrderLineInput[]): Promise<Order> {
  return api('/orders', orderSchema, {
    method: 'POST',
    body: JSON.stringify({
      idempotencyKey: crypto.randomUUID(),
      lines,
    }),
  });
}

export async function listOrders(): Promise<Order[]> {
  return api('/orders', orderListSchema);
}

export async function payOrder(orderId: string): Promise<OrderStatus> {
  return api(`/orders/${orderId}/pay`, orderStatusSchema, {
    method: 'POST',
    body: JSON.stringify({}),
  });
}
