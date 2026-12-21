/**
 * The bid comparison of `tools/timber_sale` (sale.py, compare.py, finance.py), run on the repository's own example
 * sheets. sale.test.ts holds every result here against the Python tool.
 */
import bidsCsv from "../../../tools/timber_sale/example/bids.csv" with { type: "text" };
import creditCsv from "../../../tools/timber_sale/example/credit.csv" with { type: "text" };
import paymentsCsv from "../../../tools/timber_sale/example/payments.csv" with { type: "text" };
import ratesCsv from "../../../tools/timber_sale/example/rates.csv" with { type: "text" };
import volumesCsv from "../../../tools/timber_sale/example/volumes.csv" with { type: "text" };
import { BASIS, extension, rounded, rows, scaled } from "./money";

export interface Rate {
  price: number;
  logging: number;
  haul: number;
}
export interface Bid {
  form: string;
  lump: number | null;
  fixed: number;
  commission: number;
  rates: Record<string, Rate>;
}
export interface Case {
  weight: number;
  signal: string;
  quantities: Record<string, number>;
}
export interface Facility {
  limit: number;
  annual: number;
  fee: number;
  maturity: number;
}
export type Bids = Record<string, Bid>;

export function readBids(bids: string, rates: string): Bids {
  const out: Bids = {};
  for (const r of rows(bids))
    out[r.bid!] = {
      form: r.form!,
      lump: r.lump_usd ? scaled(r.lump_usd) : null,
      fixed: scaled(r.fixed_cost_usd!),
      commission: scaled(r.commission_pct!),
      rates: {},
    };
  for (const r of rows(rates))
    out[r.bid!]!.rates[r.product!] = {
      price: scaled(r.price_usd!),
      logging: scaled(r.logging_usd!),
      haul: scaled(r.haul_usd!),
    };
  return out;
}
export const bids = readBids(bidsCsv, ratesCsv);
export const cases: Record<string, Case> = {};
for (const r of rows(volumesCsv)) {
  const c = (cases[r.case!] ??= { weight: scaled(r.probability_pct!), signal: r.signal!, quantities: {} });
  c.quantities[r.product!] = scaled(r.quantity!, 3);
}
export const facilities: Record<string, Facility> = {};
for (const r of rows(creditCsv))
  facilities[r.facility!] = {
    limit: scaled(r.limit_usd!),
    annual: scaled(r.annual_pct!),
    fee: scaled(r.fee_usd!),
    maturity: Number(r.maturity_day),
  };
const payments: Record<string, [day: number, share: number][]> = {};
for (const r of rows(paymentsCsv)) (payments[r.bid!] ??= []).push([Number(r.day), scaled(r.share_pct!)]);

export interface Flow {
  gross: number;
  commission: number;
  logging: number;
  haul: number;
  upfront: number;
  net: number;
}
export const fee = (bid: Bid, gross: number) => rounded(gross * bid.commission, BASIS);

export function settle(bid: Bid, quantities: Record<string, number>): Flow {
  let gross = bid.lump ?? 0;
  let logging = 0;
  let haul = 0;
  for (const [product, rate] of Object.entries(bid.rates)) {
    const q = quantities[product]!;
    gross += extension(q, rate.price);
    logging += extension(q, rate.logging);
    haul += extension(q, rate.haul);
  }
  const commission = fee(bid, gross);
  const upfront = bid.fixed + logging + haul;
  return { gross, commission, logging, haul, upfront, net: gross - commission - upfront };
}

export interface Row {
  bid: string;
  flows: Record<string, Flow>;
  /** Probability-weighted net, in cents times basis points. */
  weighted: number;
  mean: number;
  worst: number;
  best: number;
  peak: number;
  gap: number;
}
export function compare(all: Bids, cash: number): { rows: Row[]; best: Row | null } {
  const list = Object.entries(all).map(([name, bid]): Row => {
    const flows = Object.fromEntries(Object.entries(cases).map(([k, c]) => [k, settle(bid, c.quantities)]));
    const each = Object.values(flows);
    const weighted = Object.entries(flows).reduce((s, [k, f]) => s + cases[k]!.weight * f.net, 0);
    const peak = Math.max(...each.map((f) => f.upfront));
    return {
      bid: name,
      flows,
      weighted,
      mean: rounded(weighted, BASIS),
      worst: Math.min(...each.map((f) => f.net)),
      best: Math.max(...each.map((f) => f.net)),
      peak,
      gap: Math.max(0, peak - cash),
    };
  });
  const funded = list.filter((r) => !r.gap).sort((a, b) => b.weighted - a.weighted);
  return { rows: list, best: funded[0] ?? null };
}

/** The lowest lump sum, in cents, at which `name` earns more on average than `rival`. */
export function firstLump(all: Bids, name: string, rival: number) {
  const bid = all[name]!;
  const wins = (lump: number) => (lump - fee(bid, lump) - bid.fixed) * BASIS > rival;
  let low = 0;
  let high = 1e9;
  if (!wins(high)) return null;
  while (low < high) {
    const mid = Math.floor((low + high) / 2);
    if (wins(mid)) high = mid;
    else low = mid + 1;
  }
  return low;
}

/** One decision per signal, affordable in the most expensive case that signal allows. */
export function policy(list: Row[], cash: number, perfect = false) {
  const groups = new Map<string, string[]>();
  for (const [k, c] of Object.entries(cases)) {
    const label = perfect ? k : c.signal;
    groups.set(label, [...(groups.get(label) ?? []), k]);
  }
  let total = 0;
  const choices: Record<string, { bid: string; probability: number; mean: number }> = {};
  for (const [label, keys] of groups) {
    const scores = list
      .filter((r) => keys.every((k) => r.flows[k]!.upfront <= cash))
      .map((r) => ({ bid: r.bid, value: keys.reduce((s, k) => s + cases[k]!.weight * r.flows[k]!.net, 0) }))
      .sort((a, b) => b.value - a.value);
    if (!scores[0]) return null;
    const probability = keys.reduce((s, k) => s + cases[k]!.weight, 0);
    total += scores[0].value;
    choices[label] = { bid: scores[0].bid, probability, mean: rounded(scores[0].value, probability) };
  }
  return { choices, weighted: total };
}

/** What a volume check is worth before the bid is chosen, at a fee paid from the same cash. */
export function information(all: Bids, cash: number, paid: number) {
  const { rows: list, best } = compare(all, cash);
  if (!best) return null;
  const base = best.weighted;
  const free = policy(list, cash)!;
  const perfect = policy(list, cash, true)!;
  const bought = policy(list, cash - paid);
  let low = 0;
  let high = Math.min(cash, Math.floor((free.weighted - base) / BASIS));
  while (low < high) {
    const mid = Math.floor((low + high + 1) / 2);
    const trial = policy(list, cash - mid);
    if (trial && trial.weighted >= base + mid * BASIS) low = mid;
    else high = mid - 1;
  }
  return {
    without: best,
    free: rounded(free.weighted - base, BASIS),
    perfect: rounded(perfect.weighted - base, BASIS),
    ceiling: low,
    gain: bought ? rounded(bought.weighted - base - paid * BASIS, BASIS) : null,
    choices: bought?.choices ?? null,
  };
}

/** What the seller holds after each day on which money moves, in cents. */
export type Path = [day: number, held: number][];

/** When one volume case is paid, and how much of it after commission. */
function collections(name: string, flow: Flow) {
  const receipts = new Map<number, number>();
  let paid = 0;
  let share = 0;
  for (const [day, part] of payments[name]!) {
    share += part;
    const through = rounded((flow.gross - flow.commission) * share, BASIS);
    receipts.set(day, through - paid);
    paid = through;
  }
  return receipts;
}
/** The seller's cash under one bid with no loan. It goes below zero where the cash runs out. */
export function cashPaths(all: Bids, name: string, cash: number): Record<string, Path> {
  return Object.fromEntries(
    Object.entries(cases).map(([k, c]) => {
      const flow = settle(all[name]!, c.quantities);
      let held = cash - flow.upfront;
      const path: Path = [[0, held]];
      for (const [day, amount] of collections(name, flow)) path.push([day, (held += amount)]);
      return [k, path];
    }),
  );
}

/** One volume case on a credit line: collections repay interest, then principal, then the seller. */
function fund(flow: Flow, receipts: Map<number, number>, line: Facility, cash: number) {
  const need = Math.max(0, flow.upfront + line.fee - cash);
  if (line.fee > cash || need > line.limit) return null;
  let principal = need;
  let balance = cash + need - flow.upfront - line.fee;
  const path: Path = [[0, balance]];
  let last = 0;
  let unpaid = 0;
  let interest = 0;
  const days = new Set(receipts.keys());
  if (principal) days.add(line.maturity);
  for (const day of [...days].sort((a, b) => a - b)) {
    const payment = receipts.get(day) ?? 0;
    if (!payment && (!principal || day !== line.maturity)) continue;
    const charge = rounded(principal * line.annual * (day - last), BASIS * 365);
    last = day;
    interest += charge;
    unpaid += charge;
    const service = Math.min(payment, unpaid);
    unpaid -= service;
    const repaid = Math.min(payment - service, principal);
    principal -= repaid;
    balance += payment - service - repaid;
    path.push([day, balance]);
    if (day === line.maturity && principal + unpaid) return null;
  }
  return { net: balance - cash, draw: need, interest, path };
}
/** The best credit line for one bid, or null when none funds every case and is repaid on time. */
export function finance(all: Bids, name: string, cash: number) {
  const bid = all[name]!;
  let best: { line: string; mean: number; weighted: number; worst: number; draw: number; interest: number; paths: Record<string, Path> } | null = null;
  for (const [line, terms] of Object.entries(facilities)) {
    let weighted = 0;
    const each: { net: number; draw: number; interest: number }[] = [];
    const paths: Record<string, Path> = {};
    for (const [label, c] of Object.entries(cases)) {
      const flow = settle(bid, c.quantities);
      const result = fund(flow, collections(name, flow), terms, cash);
      if (!result) break;
      each.push(result);
      paths[label] = result.path;
      weighted += c.weight * result.net;
    }
    if (each.length < Object.keys(cases).length || (best && weighted <= best.weighted)) continue;
    best = {
      line,
      paths,
      weighted,
      mean: rounded(weighted, BASIS),
      worst: Math.min(...each.map((e) => e.net)),
      draw: Math.max(...each.map((e) => e.draw)),
      interest: Math.max(...each.map((e) => e.interest)),
    };
  }
  return best;
}
