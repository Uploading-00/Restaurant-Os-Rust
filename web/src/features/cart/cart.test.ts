import { describe, expect, it } from 'vitest';
import { addCartLine, cartSubtotalCents } from './cart';

describe('cart helpers', () => {
  it('adds a new line and increments an existing line', () => {
    const item = { itemId: 'i-1', name: 'Tea', priceCents: 1250 };
    const first = addCartLine([], item);
    expect(first).toEqual([{ ...item, quantity: 1 }]);
    const second = addCartLine(first, item);
    expect(second).toEqual([{ ...item, quantity: 2 }]);
  });

  it('calculates integer-cent subtotal', () => {
    expect(cartSubtotalCents([
      { itemId: 'i-1', name: 'Tea', priceCents: 1250, quantity: 2 },
      { itemId: 'i-2', name: 'Water', priceCents: 500, quantity: 1 },
    ])).toBe(3000);
  });
});
