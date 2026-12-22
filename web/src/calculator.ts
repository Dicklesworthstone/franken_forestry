/** The timber sale calculator as a zip, made from tools/timber_sale when the site is built. */
import { join } from "node:path";

const made = Bun.spawnSync(["python3", "-BI", join(import.meta.dir, "calculator.py")]);
if (made.exitCode || !made.stdout.length) throw Error(`The calculator did not zip: ${made.stderr}`);
export const calculator = { url: "/downloads/timber-sale.zip", bytes: new Uint8Array(made.stdout) };
