/** The forecast chain in `tools/bootchain/goldens/golden.ndjson`: each line names the digest of the line before it. */
import golden from "../../../tools/bootchain/goldens/golden.ndjson" with { type: "text" };
import { deriveKey } from "./blake3";

const encode = new TextEncoder();
const LINES = golden.trimEnd().split("\n");
export const digest = (line: string) => deriveKey("FMT-BOOTCHAIN-1/line", encode.encode(line));
const hex = (s: string) => [...encode.encode(s)].map((b) => b.toString(16).padStart(2, "0")).join("");
const unhex = (s: string) => new TextDecoder().decode(Uint8Array.from(s.match(/../g)!, (b) => parseInt(b, 16)));

/** The forecast a visitor can edit, and the price it was registered with. */
export const EDITED = 1;
export const REGISTERED = 32.5;
export interface Link {
  /** What the line says the digest before it was, and what that digest is now. */
  prev: string;
  before: string;
  digest: string;
  ok: boolean;
}
/** Rewrites one registered price. With `relink`, every later line is given the new digest of the line before it. */
export function chain(price: number, relink: boolean) {
  const lines = [...LINES];
  const record = lines[EDITED]!.match(/"record":"([0-9a-f]+)"/)![1]!;
  const changed = unhex(record).replace(`"mu":${REGISTERED}`, `"mu":${price}`);
  lines[EDITED] = lines[EDITED]!.replace(record, hex(changed));
  const links: Link[] = [];
  let before = "0".repeat(64);
  lines.forEach((line, i) => {
    const prev = line.match(/"prev":"([0-9a-f]{64})"/)![1]!;
    // The receipt was issued by someone else, so a forger cannot rewrite it.
    if (relink && prev !== before && i < lines.length - 1) line = line.replace(`"prev":"${prev}"`, `"prev":"${before}"`);
    const said = line.match(/"prev":"([0-9a-f]{64})"/)![1]!;
    links.push({ prev: said, before, digest: digest(line), ok: said === before });
    before = links.at(-1)!.digest;
  });
  return links;
}
