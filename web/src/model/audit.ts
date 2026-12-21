/** Accepted scale tickets against the buyer's statement: `tools/timber_sale --audit Ridge`, on its example sheets. */
import correctedCsv from "../../../tools/timber_sale/example/corrected.csv" with { type: "text" };
import statementCsv from "../../../tools/timber_sale/example/statement.csv" with { type: "text" };
import ticketsCsv from "../../../tools/timber_sale/example/tickets.csv" with { type: "text" };
import { extension, rows, scaled } from "./money";
import { bids } from "./sale";

export interface Side {
  product: string;
  quantity: number;
  price: number;
  gross: number;
}
export interface Line {
  ticket: string;
  accepted: Side | null;
  stated: Side | null;
  /** Positive when the statement is short of the ticket. Null when no ticket backs the line. */
  difference: number | null;
  causes: { quantity: number; product: number; rate: number; arithmetic: number } | null;
}
const bid = bids.Ridge!;
const accepted = new Map<string, Side>(
  rows(ticketsCsv).map((r) => {
    const quantity = scaled(r.quantity!, 3);
    const price = bid.rates[r.product!]!.price;
    return [r.ticket!, { product: r.product!, quantity, price, gross: extension(quantity, price) }];
  }),
);
const read = (csv: string) =>
  new Map<string, Side>(
    rows(csv).map((r) => [
      r.ticket!,
      { product: r.product!, quantity: scaled(r.quantity!, 3), price: scaled(r.price_usd!), gross: scaled(r.gross_usd!) },
    ]),
  );
export const statements = { original: read(statementCsv), corrected: read(correctedCsv) };

export function audit(stated: Map<string, Side>) {
  const lines = [...new Set([...accepted.keys(), ...stated.keys()])].sort().map((ticket): Line => {
    const a = accepted.get(ticket) ?? null;
    const s = stated.get(ticket) ?? null;
    if (!a || !s) return { ticket, accepted: a, stated: s, difference: a ? a.gross : null, causes: null };
    // Reprice one change at a time, so that the parts add to the difference to the cent.
    const quantity = extension(s.quantity, a.price);
    const agreed = bid.rates[s.product]!.price;
    const product = extension(s.quantity, agreed);
    const rate = extension(s.quantity, s.price);
    return {
      ticket,
      accepted: a,
      stated: s,
      difference: a.gross - s.gross,
      causes: { quantity: a.gross - quantity, product: quantity - product, rate: product - rate, arithmetic: rate - s.gross },
    };
  });
  const sum = (pick: (l: Line) => number) => lines.reduce((t, l) => t + pick(l), 0);
  return {
    lines,
    expected: sum((l) => l.accepted?.gross ?? 0),
    stated: sum((l) => l.stated?.gross ?? 0),
    short: sum((l) => Math.max(0, l.difference ?? 0)),
    excess: sum((l) => Math.max(0, -(l.difference ?? 0))),
    unmatched: sum((l) => (l.accepted ? 0 : l.stated!.gross)),
    exceptions: lines.filter((l) => l.difference !== 0).length,
  };
}
