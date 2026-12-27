import { expect, test } from "bun:test";
import { BufferAttribute, Matrix3, Matrix4, Quaternion, Vector3 } from "three";
import { original } from "./fast";
import { rng } from "./lib";

const bytes = (a: BufferAttribute) => new Uint8Array(a.array.buffer, a.array.byteOffset, a.array.byteLength);
const u = rng(9);
/** Points of all kinds: ordinary, negative zero, tiny, huge, and whole zeros (a normal of no length). */
const points = (n: number) => {
  const a = new Float32Array(n * 3);
  for (let i = 0; i < a.length; i++) {
    const r = u();
    a[i] = r < 0.05 ? -0 : r < 0.1 ? 0 : r < 0.15 ? (u() - 0.5) * 1e-7 : r < 0.2 ? (u() - 0.5) * 1e7 : (u() - 0.5) * 40;
  }
  a.fill(0, 30, 36);
  a[36] = NaN;
  return a;
};
const matrices = [
  new Matrix4(),
  new Matrix4().compose(new Vector3(3, -7, 120), new Quaternion(0.3, -0.5, 0.1, 0.8).normalize(), new Vector3(1.5, 0.25, 2)),
  new Matrix4().compose(new Vector3(-0.5, 2, 0), new Quaternion(-0.7, 0.1, 0.6, -0.2).normalize(), new Vector3(-1, 1, 1)),
  new Matrix4().makeScale(0, 1, 1),
  new Matrix4().makePerspective(-1, 1, 0.7, -0.7, 0.1, 900),
  new Matrix4().makeRotationY(Math.PI / 2).setPosition(-12.25, 0.375, 1e5),
];

test("points moved on the array are three.js's, to the bit", () => {
  for (const [k, m] of matrices.entries()) {
    const src = points(4000);
    const [mine, theirs] = [new BufferAttribute(src.slice(), 3), new BufferAttribute(src.slice(), 3)];
    mine.applyMatrix4(m);
    original.applyMatrix4.call(theirs, m);
    expect({ k, same: Buffer.compare(bytes(mine), bytes(theirs)) === 0 }).toEqual({ k, same: true });
  }
});

test("normals turned on the array are three.js's, to the bit", () => {
  for (const [k, m] of matrices.entries()) {
    const n = new Matrix3().getNormalMatrix(m);
    const src = points(4000);
    const [mine, theirs] = [new BufferAttribute(src.slice(), 3), new BufferAttribute(src.slice(), 3)];
    mine.applyNormalMatrix(n);
    original.applyNormalMatrix.call(theirs, n);
    expect({ k, same: Buffer.compare(bytes(mine), bytes(theirs)) === 0 }).toEqual({ k, same: true });
  }
});

test("other attributes still go three.js's way", () => {
  const m = matrices[1]!;
  const n = new Matrix3().getNormalMatrix(m);
  const kinds = [
    () => new BufferAttribute(new Int8Array([127, 0, -128, 5, 9, -3]), 3, true),
    () => new BufferAttribute(new Float32Array([1, 2, 3, 4, 5, 6, 7, 8]), 4),
    () => new BufferAttribute(new Uint16Array([1, 2, 3, 400, 500, 600]), 3, true),
  ];
  for (const make of kinds) {
    const [mine, theirs] = [make(), make()];
    mine.applyMatrix4(m);
    original.applyMatrix4.call(theirs, m);
    expect(Array.from(mine.array)).toEqual(Array.from(theirs.array));
    const [a, b] = [make(), make()];
    a.applyNormalMatrix(n);
    original.applyNormalMatrix.call(b, n);
    expect(Array.from(a.array)).toEqual(Array.from(b.array));
  }
});
