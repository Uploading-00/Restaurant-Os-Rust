import type { CartLine } from './schemas';

export function addCartLine(lines: CartLine[], item: Omit<CartLine, 'quantity'>): CartLine[] {
  const existing = lines.find((line) => line.itemId === item.itemId);
  if (existing) {
    return lines.map((line) =>
      line.itemId === item.itemId ? { ...line, quantity: line.quantity + 1 } : line,
    );
  }
  return [...lines, { ...item, quantity: 1 }];
}

export function cartSubtotalCents(lines: CartLine[]): number {
  return lines.reduce((sum, line) => sum + line.priceCents * line.quantity, 0);
}
