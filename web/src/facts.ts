/** Amounts quoted in more than one place, each worked out by the model behind the figure it links to. */
import { sabine } from "./engine/bake";
import * as bids from "./figures/bids";
import * as cruise from "./figures/cruise";
import * as haul from "./figures/haul";
import * as hold from "./figures/hold";
import { audit as check, statements } from "./model/audit";
import { current, net } from "./model/dispatch";
import { bids as offers, compare, information } from "./model/sale";

const cash = compare(offers, bids.start.cash);
export const ranked = [...cash.rows].sort((a, b) => b.weighted - a.weighted);
export const crew = net(current());
export const short = check(statements.original);
export const facts = {
  lead: ranked[0]!.mean - ranked[1]!.mean,
  haul: haul.best.net - crew,
  short: short.short,
  check: information(offers, bids.start.cash, cruise.start)!.ceiling,
  flip: hold.flips.cut,
  /** Of road in the Sabine County map. */
  miles: sabine.edges.reduce((sum, e) => sum + e[2], 0) / 1_609_344,
};
