/** Whole truckloads to mills with shared and per-product slots: `tools/timber_sale --dispatch`, on its example sheets. */
import bidsCsv from "../../../tools/timber_sale/dispatch_example/bids.csv" with { type: "text" };
import intakeCsv from "../../../tools/timber_sale/dispatch_example/intake.csv" with { type: "text" };
import loadsCsv from "../../../tools/timber_sale/dispatch_example/loads.csv" with { type: "text" };
import ratesCsv from "../../../tools/timber_sale/dispatch_example/rates.csv" with { type: "text" };
import { rows, scaled } from "./money";
import { readBids, settle } from "./sale";

export interface Load {
  id: string;
  product: string;
  quantity: number;
  current: string;
}
export interface Mill {
  name: string;
  slots: number;
  limits: Record<string, number>;
  fixed: number;
}
const bids = readBids(bidsCsv, ratesCsv);
export const loads: Load[] = rows(loadsCsv).map((r) => ({
  id: r.load!,
  product: r.product!,
  quantity: scaled(r.quantity!, 3),
  current: r.current_bid!,
}));
export const mills: Mill[] = [];
for (const r of rows(intakeCsv)) {
  let mill = mills.find((m) => m.name === r.bid);
  if (!mill) mills.push((mill = { name: r.bid!, slots: Number(r.slots), limits: {}, fixed: bids[r.bid!]!.fixed }));
  mill.limits[r.product!] = Number(r.product_slots);
}
export const rate = (mill: string, product: string) => bids[mill]!.rates[product]!;

/** What one load leaves the seller at one mill, before that mill's setup fee. */
const value = new Map<string, number>();
for (const l of loads)
  for (const m of mills) {
    const bid = bids[m.name]!;
    value.set(`${l.id} ${m.name}`, settle({ ...bid, fixed: 0, rates: { [l.product]: bid.rates[l.product]! } }, { [l.product]: l.quantity }).net);
  }
export const worth = (load: string, mill: string) => value.get(`${load} ${mill}`)!;

export type Plan = Record<string, string>;
export const current = (): Plan => Object.fromEntries(loads.map((l) => [l.id, l.current]));

export const net = (plan: Plan) =>
  Object.entries(plan).reduce((s, [l, m]) => s + worth(l, m), 0) -
  mills.reduce((s, m) => s + (Object.values(plan).includes(m.name) ? m.fixed : 0), 0);

/** What stops `load` from going to `mill` under this plan, or null when there is room. */
export function blocked(plan: Plan, load: Load, mill: Mill, slots = mill.slots): string | null {
  const there = loads.filter((l) => l.id !== load.id && plan[l.id] === mill.name);
  if (!slots) return "closed";
  if (!mill.limits[load.product]) return `takes no ${load.product}`;
  if (there.length >= slots) return "full";
  if (there.filter((l) => l.product === load.product).length >= mill.limits[load.product]!) return `no ${load.product} slot left`;
  return null;
}

/**
 * The best complete plan, fewest moves on a tie. Loads of one product differ only in weight, so a search over how many
 * of each product go to each mill would do; twelve loads are few enough to branch on directly, with a bound.
 */
export function optimize(caps: Record<string, number> = {}): { plan: Plan; net: number } | { short: number } {
  const slots = mills.map((m) => caps[m.name] ?? m.slots);
  const order = [...loads].sort((a, b) => a.product.localeCompare(b.product) || b.quantity - a.quantity);
  const top = order.map((l) => Math.max(...mills.map((m) => (m.limits[l.product] ? worth(l.id, m.name) : -Infinity))));
  const rest = top.map((_, i) => top.slice(i).reduce((s, v) => s + v, 0)).concat(0);
  const used = mills.map(() => 0);
  const by = mills.map(() => ({}) as Record<string, number>);
  const pick: number[] = [];
  let best = -Infinity;
  let moves = Infinity;
  let found: number[] | null = null;
  let most = 0;
  const walk = (i: number, sum: number, moved: number) => {
    if (i > most) most = i;
    if (i === order.length) {
      if (sum > best || (sum === best && moved < moves)) [best, moves, found] = [sum, moved, [...pick]];
      return;
    }
    if (sum + rest[i]! < best) return;
    const l = order[i]!;
    const tries = mills
      .map((m, k) => ({ m, k, v: worth(l.id, m.name) - (used[k] ? 0 : m.fixed) }))
      .filter(({ m, k }) => used[k]! < slots[k]! && (by[k]![l.product] ?? 0) < m.limits[l.product]!)
      .sort((a, b) => b.v - a.v);
    for (const { m, k, v } of tries) {
      used[k]!++;
      by[k]![l.product] = (by[k]![l.product] ?? 0) + 1;
      pick.push(k);
      walk(i + 1, sum + v, moved + Number(m.name !== l.current));
      pick.pop();
      by[k]![l.product]!--;
      used[k]!--;
    }
  };
  walk(0, 0, 0);
  if (!found) return { short: loads.length - capacity(slots) };
  return { plan: Object.fromEntries(order.map((l, i) => [l.id, mills[(found as number[])[i]!]!.name])), net: best };
}

/** The most loads that fit. Augmenting paths over a load-to-slot graph. */
function capacity(slots: number[]) {
  const at = new Map<string, number>();
  const room = (k: number, product: string) => {
    const there = loads.filter((l) => at.get(l.id) === k);
    return there.length < slots[k]! && there.filter((l) => l.product === product).length < mills[k]!.limits[product]!;
  };
  const place = (l: Load, seen: Set<string>): boolean => {
    for (let k = 0; k < mills.length; k++) if (room(k, l.product)) return at.set(l.id, k), true;
    for (let k = 0; k < mills.length; k++) {
      if (!slots[k] || !mills[k]!.limits[l.product]) continue;
      for (const o of loads) {
        if (at.get(o.id) !== k || seen.has(o.id)) continue;
        seen.add(o.id);
        at.delete(o.id);
        if (room(k, l.product)) {
          at.set(l.id, k);
          if (place(o, seen)) return true;
          at.delete(l.id);
        }
        at.set(o.id, k);
      }
    }
    return false;
  };
  let n = 0;
  for (const l of loads) if (place(l, new Set())) n++;
  return n;
}
