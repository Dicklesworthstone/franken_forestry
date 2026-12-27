import { expect, test } from "bun:test";
import type { BufferGeometry } from "three";
import { tractor, tractoring, trailer, trailing } from "../machines/fleet";
import { Piece } from "../machines/parts";
import { outfit, outfitting, trailerBody, trailering } from "../machines/truck";
import { Kit } from "./kit";

/** Runs the steps of each generator turn about until all are done, and says how many turns that took. */
const turnAbout = (steps: Generator[]) => {
  const done = steps.map(() => false);
  let turns = 0;
  while (done.some((d) => !d)) {
    steps.forEach((s, i) => (done[i] ||= !!s.next().done));
    turns++;
  }
  return turns;
};
const same = (got: BufferGeometry, want: BufferGeometry) => {
  expect(Object.keys(got.attributes).sort()).toEqual(Object.keys(want.attributes).sort());
  for (const name of Object.keys(want.attributes)) expect(got.getAttribute(name).array).toEqual(want.getAttribute(name).array);
  expect(got.index?.array).toEqual(want.index?.array);
};

test("log piles made half at a time, turn about, are the piles made at once", () => {
  const piles: Parameters<Kit["piling"]>[] = [
    [0, 0, 0, 13, 9, 4.6, "saw", 11, { turn: 0.45 }],
    [3, 1, -2, 9.4, 10.4, 3.45, "chip", 62, {}],
    [0, -0.62, 0, 9.4, 1.9, 1.25, "saw", 66, { round: true }],
  ];
  const kits = piles.map(() => new Kit());
  const turns = turnAbout(piles.map((a, i) => kits[i]!.piling(...a)));
  expect(turns).toBeGreaterThan(1);
  piles.forEach((a, i) => {
    const once = new Kit();
    once.pile(...a);
    same(kits[i]!.build(), once.build());
  });
});

test("the truck's fittings and trailer body made a part at a time, turn about, are the ones made at once", () => {
  const [fit, body, bare] = [new Piece(), new Piece(), new Piece()];
  const turns = turnAbout([outfitting(fit), trailering(body), outfitting(bare, false)]);
  expect(turns).toBeGreaterThan(2);
  const [a, b, c] = [new Piece(), new Piece(), new Piece()];
  outfit(a);
  trailerBody(b);
  outfit(c, false);
  same(fit.build(), a.build());
  same(body.build(), b.build());
  same(bare.build(), c.build());
});

test("the haul's tractor and trailer made a part at a time, turn about, are the ones made at once", () => {
  const [cab, bed] = [new Piece(), new Piece()];
  const turns = turnAbout([tractoring(cab), trailing(bed)]);
  expect(turns).toBeGreaterThan(4);
  same(cab.build(), tractor().build());
  same(bed.build(), trailer().build());
});
