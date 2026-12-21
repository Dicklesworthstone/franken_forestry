/** BLAKE3 in key-derivation mode, enough to recompute the line digests of `tools/bootchain`. Checked against its goldens. */
const IV = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
const ORDER = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];
const CHUNK_START = 1;
const CHUNK_END = 2;
const PARENT = 4;
const ROOT = 8;
const CONTEXT = 32;
const MATERIAL = 64;

function compress(cv: number[], block: number[], counter: number, length: number, flags: number) {
  const s = [...cv, IV[0]!, IV[1]!, IV[2]!, IV[3]!, counter, 0, length, flags];
  let m = block;
  const g = (a: number, b: number, c: number, d: number, x: number, y: number) => {
    const turn = (v: number, n: number) => (v >>> n) | (v << (32 - n));
    s[a] = (s[a]! + s[b]! + x) | 0;
    s[d] = turn(s[d]! ^ s[a]!, 16);
    s[c] = (s[c]! + s[d]!) | 0;
    s[b] = turn(s[b]! ^ s[c]!, 12);
    s[a] = (s[a]! + s[b]! + y) | 0;
    s[d] = turn(s[d]! ^ s[a]!, 8);
    s[c] = (s[c]! + s[d]!) | 0;
    s[b] = turn(s[b]! ^ s[c]!, 7);
  };
  for (let round = 0; ; round++) {
    g(0, 4, 8, 12, m[0]!, m[1]!);
    g(1, 5, 9, 13, m[2]!, m[3]!);
    g(2, 6, 10, 14, m[4]!, m[5]!);
    g(3, 7, 11, 15, m[6]!, m[7]!);
    g(0, 5, 10, 15, m[8]!, m[9]!);
    g(1, 6, 11, 12, m[10]!, m[11]!);
    g(2, 7, 8, 13, m[12]!, m[13]!);
    g(3, 4, 9, 14, m[14]!, m[15]!);
    if (round === 6) break;
    m = ORDER.map((i) => m[i]!);
  }
  return cv.map((_, i) => s[i]! ^ s[i + 8]!);
}
/** The last compression of a subtree, held back so that the root can be flagged. */
type Last = (extra: number) => number[];
const words = (bytes: Uint8Array) => {
  const out = new Array<number>(16).fill(0);
  bytes.forEach((b, i) => (out[i >> 2]! |= b << (8 * (i & 3))));
  return out;
};
function tree(key: number[], input: Uint8Array, first: number, flags: number): Last {
  if (input.length <= 1024) {
    let cv = key;
    const blocks = Math.max(1, Math.ceil(input.length / 64));
    for (let i = 0; i < blocks - 1; i++) cv = compress(cv, words(input.subarray(i * 64, i * 64 + 64)), first, 64, flags | (i ? 0 : CHUNK_START));
    const tail = input.subarray((blocks - 1) * 64);
    return (extra) => compress(cv, words(tail), first, tail.length, flags | (blocks === 1 ? CHUNK_START : 0) | CHUNK_END | extra);
  }
  // The left side holds the largest power of two chunks that leaves something on the right.
  let left = 1024;
  while (left * 2 < input.length) left *= 2;
  const pair = [...tree(key, input.subarray(0, left), first, flags)(0), ...tree(key, input.subarray(left), first + left / 1024, flags)(0)];
  return (extra) => compress(key, pair, 0, 64, flags | PARENT | extra);
}
export function deriveKey(context: string, material: Uint8Array) {
  const key = tree(IV, new TextEncoder().encode(context), 0, CONTEXT)(ROOT);
  return tree(key, material, 0, MATERIAL)(ROOT)
    .map((w) => [0, 8, 16, 24].map((s) => ((w >>> s) & 255).toString(16).padStart(2, "0")).join(""))
    .join("");
}
