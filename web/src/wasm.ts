/**
 * bun run wasm             verify the committed release (also checked on every site build)
 * bun run wasm RAW.wasm    optimise a Rust build and compare it to the release
 * bun run wasm --rebuild   compile the extracted source kit via RCH, then compare
 */
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import release from "../wasm/release.json";
import { checkHash, loadRelease } from "./engine/release";

const { bytes } = loadRelease();
const digest = release.sha256["wasm/engine.wasm"];

async function rebuild() {
  const path = process.env.FFOREST_WEB_ENGINE;
  if (!path) throw Error("Set FFOREST_WEB_ENGINE to the separate source export described in wasm/SOURCE.md");
  const cwd = resolve(path);
  for (const [name, expected] of Object.entries(release.sourceSha256)) {
    checkHash(name, readFileSync(join(cwd, name)), expected);
  }
  const pkg = "web/wasm/pkg";
  const output = `${pkg}/wasm32-unknown-unknown/release`;
  const dest = mkdtempSync(join(tmpdir(), "fforest-web-"));
  // This kit is self-contained. RCH classifies cargo rustc as a job and delivers the named artifact directory.
  const cmd = [
    "rch", "exec", "--require-remote", "--job", "--result-dir", output, "--result-dest", dest, "--",
    "cargo", "rustc", "-j", "2", "--offline", "--locked", "--release", "-Z", "trim-paths",
    "--config", 'profile.release.trim-paths="object"', "--target", "wasm32-unknown-unknown",
    "--manifest-path", "Cargo.toml", "-p", "fforest-web", "--lib", "--target-dir", pkg,
  ];
  const env = { ...process.env, RCH_QUEUE_WHEN_BUSY: "1", RCH_REQUIRE_REMOTE: "1", RCH_BUILD_SLOTS: "2" };
  const code = await Bun.spawn(cmd, { cwd, env, stdout: "inherit", stderr: "inherit" }).exited;
  if (code) throw Error(`RCH exited with ${code}`);
  const raw = join(dest, output, "fforest_web.wasm");
  console.log("RCH output", raw);
  return raw;
}

const arg = process.argv[2];
if (arg) {
  const raw = arg === "--rebuild" ? await rebuild() : resolve(arg);
  checkHash("Rust output", readFileSync(raw), release.rawSha256);
  const version = Bun.spawnSync(["wasm-opt", "--version"]);
  if (version.exitCode || version.stdout.toString().match(/wasm-opt version (\d+)/)?.[1] !== String(release.binaryen)) {
    throw Error(`Use Binaryen ${release.binaryen} for the byte comparison`);
  }
  const features = ["bulk-memory", "bulk-memory-opt", "multivalue", "mutable-globals", "nontrapping-float-to-int", "reference-types", "sign-ext"];
  const opt = Bun.spawn(["wasm-opt", "-O3", ...features.map((f) => `--enable-${f}`), "--strip-debug", "--strip-producers", raw, "-o", "-"], {
    env: { ...process.env, BINARYEN_CORES: "1" }, stderr: "inherit", stdout: "pipe",
  });
  const result = new Uint8Array(await new Response(opt.stdout).arrayBuffer());
  if (await opt.exited) throw Error(`Could not optimise ${raw} with wasm-opt`);
  checkHash("Optimised module", result, digest);
  console.log("Rebuilt module matches the distributed bytes.");
}
console.log(`engine.wasm: ${bytes.length} bytes, ${Bun.gzipSync(bytes).length} gzipped, SHA-256 ${digest}`);
