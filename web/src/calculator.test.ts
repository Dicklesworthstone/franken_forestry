import { expect, test } from "bun:test";
import { mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { calculator } from "./calculator";

test("the downloaded calculator holds every file of the tool and answers where it was unzipped", () => {
  const dir = mkdtempSync(join(tmpdir(), "timber sale "));
  try {
    writeFileSync(join(dir, "timber-sale.zip"), calculator.bytes);
    const run = (...args: string[]) => {
      const done = Bun.spawnSync(["python3", "-BI", ...args], { cwd: dir });
      expect(done.exitCode, done.stderr.toString()).toBe(0);
      return done.stdout.toString();
    };
    run("-m", "zipfile", "-e", "timber-sale.zip", ".");
    const list = (from: string) => readdirSync(from, { recursive: true }).map(String).filter((f) => /\.\w+$/.test(f) && !f.includes("__pycache__")).sort();
    expect(list(join(dir, "timber_sale"))).toEqual(list(join(import.meta.dir, "../../tools/timber_sale")));
    expect(run("timber_sale")).toContain("python3 timber_sale --new my-sale");
    expect(run("timber_sale", "timber_sale/example", "--cash", "150000")).toContain("Highest funded mean net  Ridge");
  } finally {
    rmSync(dir, { recursive: true });
  }
});
