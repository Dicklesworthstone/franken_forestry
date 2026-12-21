/** Whole cents and thousandths of a ton, as `tools/timber_sale/sale.py` keeps them. */

export const BASIS = 10_000;

/** The nearest integer to n/d, ties to even. Every product in these examples is far below 2^53. */
export function rounded(n: number, d: number) {
  const q = Math.floor(n / d);
  const r = n - q * d;
  return q + (2 * r > d || (2 * r === d && q % 2 !== 0) ? 1 : 0);
}
/** Thousandths of a ton at cents a ton, in cents. */
export const extension = (quantity: number, price: number) => rounded(quantity * price, 1000);

export function dollars(cents: number, places = 2) {
  const n = places ? Math.abs(cents) / 100 : Math.round(Math.abs(cents) / 100);
  const text = n.toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places });
  return `${cents < 0 && Number(n.toFixed(places)) !== 0 ? "−" : ""}$${text}`;
}
/** A change, with its sign always shown. */
export const change = (cents: number, places = 2) => (cents > 0 ? "+" : "") + dollars(cents, places);
export const tons = (thousandths: number) =>
  (thousandths / 1000).toLocaleString("en-US", { maximumFractionDigits: 3 });

/** A decimal string with up to `places` places, scaled to an integer. */
export function scaled(text: string, places = 2) {
  const m = text.match(/^(\d+)(?:\.(\d+))?$/);
  if (!m || (m[2]?.length ?? 0) > places) throw Error(`Not an unsigned decimal: ${text}`);
  return Number(m[1]! + (m[2] ?? "").padEnd(places, "0"));
}
/** The example sheets hold no quoted cells, so a comma always ends one. */
export function rows(csv: string): Record<string, string>[] {
  const [head, ...body] = csv.trim().split(/\r?\n/).map((l) => l.split(","));
  return body.map((cells) => Object.fromEntries(head!.map((h, i) => [h, cells[i] ?? ""])));
}
