import { expect, test } from "bun:test";
import { resolve } from "node:path";
import release from "../../wasm/release.json";
import { checkHash, checkModule, loadRelease } from "./release";

test("a stale or empty browser engine fails before the site renders", () => {
  const { bytes } = loadRelease();
  bytes[bytes.length - 1] = bytes.at(-1)! ^ 1;
  expect(() => checkHash("engine", bytes, release.sha256["wasm/engine.wasm"])).toThrow("SHA-256");
  const stub = new WebAssembly.Module(Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0));
  expect(() => checkModule(stub)).toThrow("memory");
});

test("the rebuild verifier rejects the shipped module as raw Rust output before calling Binaryen", () => {
  const check = Bun.spawnSync([process.execPath, "src/wasm.ts", "wasm/engine.wasm"], {
    cwd: resolve(import.meta.dir, "../.."),
  });
  expect(check.exitCode).not.toBe(0);
  expect(check.stderr.toString()).toContain("Rust output differs from wasm/release.json");
});

test("the source download contains every pinned client input and the site's field data", () => {
  const check = Bun.spawnSync(["python3", "-BI", "-c", `
import hashlib, json, pathlib, zipfile
root = pathlib.Path.cwd()
pins = json.loads((root / "wasm/release.json").read_text())
with zipfile.ZipFile(root / "static/downloads/fforest-web-source.zip") as kit:
    prefix = "fforest-web/"
    assert sorted(kit.namelist()) == sorted(prefix + name for name in pins["sourceSha256"])
    for path, digest in pins["sourceSha256"].items():
        assert hashlib.sha256(kit.read(prefix + path)).hexdigest() == digest, path
    for name in ("growth.json", "roads.json"):
        assert kit.read(prefix + "forestry/web/wasm/data/" + name) == (root / "wasm/data" / name).read_bytes()
    assert kit.read(prefix + "README.md") == (root / "wasm/SOURCE.md").read_bytes()
    assert kit.read(prefix + "LICENSE") == (root.parent / "LICENSE").read_bytes()
    assert pins["forestryCommit"].encode() in kit.read(prefix + "README.md")
    assert pins["landbaseCommit"].encode() in kit.read(prefix + "README.md")
`], { cwd: resolve(import.meta.dir, "../..") });
  expect(check.exitCode, check.stderr.toString()).toBe(0);
});
