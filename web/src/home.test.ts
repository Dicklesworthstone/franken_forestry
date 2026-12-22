import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { runs } from "./home";
import { earns } from "./panels";
import { loads, worth } from "./model/dispatch";

const repo = join(import.meta.dir, "../..");

test("the terminal output on the front page is what the tool prints today", () => {
  for (const [id, , args] of runs) {
    // Finding discrepancies is the expected outcome of the sample audit.
    const done = Bun.spawnSync(["python3", "-BI", "timber_sale", ...args.split(" ")], { cwd: join(repo, "tools") });
    expect(done.exitCode, `${id}: ${done.stderr}`).toBe(id === "audit" ? 1 : 0);
    expect(done.stdout.toString(), `${id}: ${done.stderr}`).toBe(readFileSync(join(import.meta.dir, "model/output", `${id}.txt`), "utf8"));
  }
});

test("the load table on the front page is in whole dollars", () => {
  const first = loads[0]!;
  expect(earns()).toContain(`<b>${Math.round(worth(first.id, first.current) / 100)}</b>`);
  expect(worth(first.id, first.current)).toBeGreaterThan(10_000);
});
