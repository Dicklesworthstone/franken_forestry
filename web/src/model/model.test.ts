import { describe, expect, test } from "bun:test";
import { join, resolve } from "node:path";
import { audit, statements } from "./audit";
import { current, loads, mills, net, optimize } from "./dispatch";
import { bands, discounted, undiscounted } from "./hold";
import { project } from "./stand";
import { compare, finance, firstLump, information, bids } from "./sale";

const root = resolve(import.meta.dir, "../../..");
const tool = join(root, "tools/timber_sale");
/** The Python tool's own answer. An audit that finds discrepancies exits 1 by design. */
function python(folder: string, ...args: string[]) {
  const run = Bun.spawnSync(["python3", "-BI", tool, join(tool, folder), ...args, "--json"], { cwd: root });
  if (run.exitCode > 1) throw Error(run.stderr.toString());
  return JSON.parse(run.stdout.toString());
}

describe("bids", () => {
  for (const cash of [60_000, 101_000, 125_000, 139_999.99, 140_000, 150_000])
    test(`match the tool with $${cash} in cash`, () => {
      const cents = Math.round(cash * 100);
      const ours = compare(bids, cents);
      const theirs = python("example", "--cash", String(cash), "--cruise-fee", "1250");
      for (const r of ours.rows) {
        const t = theirs.bids[r.bid];
        expect([r.weighted, r.mean, r.worst, r.peak, r.gap]).toEqual([
          t.weighted_net_cent_bp, t.mean_net_cents, t.worst_net_cents, t.peak_upfront_cents, t.funding_gap_cents,
        ]);
        for (const [k, f] of Object.entries(r.flows)) {
          expect(f.net).toBe(t.by_case[k].net_cents);
          expect(f.upfront).toBe(t.by_case[k].upfront_cents);
        }
      }
      expect(ours.best ? [ours.best.bid] : []).toEqual(theirs.best_funded_bids);
      const info = information(bids, cents, 125_000);
      if (theirs.cruise) {
        expect(info!.ceiling).toBe(theirs.cruise.max_break_even_fee_cents);
        expect(Object.fromEntries(Object.entries(info!.choices ?? {}).map(([k, v]) => [k, [v.bid]]))).toEqual(
          Object.fromEntries(Object.entries(theirs.cruise.paid_choices ?? {}).map(([k, v]: any) => [k, v.bids])),
        );
      } else expect(info).toBeNull();
    });
  test("the figures the README quotes", () => {
    const at = compare(bids, 15_000_000);
    expect(at.rows.map((r) => [r.bid, r.mean])).toEqual([["Oak", 10_350_000], ["Creek", 10_271_125], ["Ridge", 11_697_950]]);
    expect(firstLump(bids, "Oak", at.best!.weighted)).toBe(12_418_896);
    const check = information(bids, 15_000_000, 125_000)!;
    expect([check.free, check.perfect, check.ceiling, check.gain]).toEqual([660_650, 660_650, 660_650, 535_650]);
    expect(finance(bids, "Ridge", 12_500_000)).toMatchObject({
      line: "Bridge", mean: 11_641_039, worst: 7_657_400, draw: 1_550_000, interest: 27_644,
    });
  });
});

describe("dispatch", () => {
  const theirs = python("dispatch_example", "--dispatch");
  test("today's plan and the best one", () => {
    expect(net(current())).toBe(theirs.current.net_cents);
    const best = optimize();
    if ("short" in best) throw Error("no plan");
    expect([best.net, net(best.plan)]).toEqual([theirs.optimal.net_cents, theirs.optimal.net_cents]);
    expect(loads.filter((l) => best.plan[l.id] !== l.current).length).toBe(8);
  });
  test("each mill closed, or with one more slot", () => {
    for (const m of mills) {
      const closed = optimize({ [m.name]: 0 });
      const t = theirs.closed[m.name];
      if ("short" in closed) expect(loads.length - closed.short).toBe(t.max_loads);
      else expect(closed.net).toBe(t.net_cents);
      const more = optimize({ [m.name]: m.slots + 1 });
      expect("net" in more && more.net).toBe(theirs.extra_slot[m.name].net_cents);
    }
  });
});

describe("audit", () => {
  test("matches the tool ticket by ticket", () => {
    const ours = audit(statements.original);
    const theirs = python("example", "--audit", "Ridge");
    expect([ours.expected, ours.stated, ours.short, ours.excess, ours.unmatched, ours.exceptions]).toEqual([
      theirs.expected_cents, theirs.stated_cents, theirs.gross_short_cents, theirs.matched_excess_cents,
      theirs.unmatched_cents, theirs.exception_count,
    ]);
    for (const l of theirs.lines) {
      const mine = ours.lines.find((o) => o.ticket === l.ticket)!;
      expect(mine.difference).toBe(l.difference_cents);
      if (mine.causes) expect(mine.causes).toEqual(l.causes_cents);
    }
    expect(audit(statements.corrected).exceptions).toBe(0);
  });
});

describe("harvest or hold", () => {
  test("the engine's report at $2.30, and the README's price bands", () => {
    expect(undiscounted(230)).toEqual({ low: -207_000, high: -142_200, outcome: "hold" });
    expect(bands(undiscounted)).toEqual({ hold: 274, harvest: 295 });
  });
  test("the README's payment table at $3 and 10%", () => {
    expect(discounted(300, 61, 61)).toEqual({ low: 44_003, high: 97_558, outcome: "harvest" });
    expect(discounted(300, 61, 730)).toEqual({ low: -31_718, high: 21_837, outcome: "overlap" });
    expect(discounted(300, 730, 730)).toEqual({ low: -107_439, high: -53_884, outcome: "hold" });
  });
});

describe("the stand", () => {
  const thinned = project(true);
  const left = project(false);
  const at = (rows: typeof thinned, year: number) => rows.find((r) => r.year === year)!;
  test("the README's first balance and two-year totals", () => {
    expect(at(left, 2026).volume).toBeCloseTo(2922.99, 2);
    expect(at(thinned, 2026).removed).toBeCloseTo(974.19, 1);
    expect(at(thinned, 2027).volume).toBeCloseTo(2044.82, 1);
    expect(at(thinned, 2028).volume).toBeCloseTo(2142.0, 1);
    expect(at(left, 2028).volume).toBeCloseTo(3193.5, 1);
  });
  test("the README's two rotations", () => {
    expect([at(left, 2043).trees, at(left, 2075).trees]).toEqual([450, 540]);
    const total = (rows: typeof thinned) => at(rows, 2075).removed + at(rows, 2075).volume;
    expect(at(left, 2072).trees * 0.98 ** (1 / 5)).toBeCloseTo(398.629, 2);
    expect(total(thinned)).toBeCloseTo(7302.34, 1);
    expect(total(left)).toBeCloseTo(7998.04, 1);
  });
});
