# `xtask ci` under dsr (BD-021, ADR-SCOPE-05, §31.10)

dsr runs `xtask ci` and nothing else on every candidate revision (a full commit id with a clean tree), locally and
on a build host registered in `registries/hosts.toml`. It carries no check logic of its own. There is no GitHub
Actions workflow: a `.github/workflows` file fails GATE-SCOPE-01 with FFOREST-REF-523.

## Owner setup (agents never write these)

1. Add `[[host]]` rows to `registries/hosts.toml`, one for this machine (`kind = "local"`) and one for the build
   host (`kind = "build"`). Each row has an `id` and `os`/`arch` in Rust's `std::env::consts` names. Until a row
   exists, `xtask ci` refuses FFOREST-REF-240 (exit 8).
2. Add this entry under `tools:` in `~/.config/dsr/repos.yaml`. The host id is this machine's row:

   ```yaml
     franken_forestry:
       local_path: <checkout of franken_forestry>
       repo: Dicklesworthstone/franken_forestry
       language: rust
       checks:
         - FFOREST_HOST=<local host id> cargo run -q -p xtask --locked -- ci
   ```

## One candidate revision

`xtask ci` checks the host registration and clean checkout before building the
canonical binary. It matches the full commit, tree and tracked files again
after the build and before writing a receipt. It also checks `HEAD` before
each step and the binary digest at the end. A mismatch refuses with
FFOREST-REF-240 (exit 8) and leaves no new receipt or note. Even an empty
commit changes the candidate. Use a dedicated checkout for the whole run.

```bash
# local: a fresh checkout of the candidate commit
FFOREST_HOST=<local id> cargo run -q -p xtask --locked -- ci        # exit = first failing step's; note written
# build host: a fresh checkout of the same commit
FFOREST_HOST=<build id> cargo run -q -p xtask --locked -- ci
# bring the build host's receipt into the local note (union joins the two receipts with a blank line)
git fetch <build-host remote> refs/notes/fforest-ci:refs/notes/fforest-ci-remote
git notes --ref=refs/notes/fforest-ci merge -s union refs/notes/fforest-ci-remote
cargo run -q -p xtask --locked -- ci compare <commit>               # 0: equal on every bound field but host and timings
# land: the commit and its receipts together
git push --atomic <operator-held remote> <commit>:refs/heads/main refs/notes/fforest-ci
```

For `ci compare`, every receipt must bind the named commit, its tree and its lock file.
The command reads the host registry at that commit. At least one receipt must be from
a registered local host and one from a registered build host. Reruns on the same host
can accompany this pair. Unknown hosts and missing roles refuse with 240.
Output digests can differ when logs include timings or temporary paths. The command
reports those differences separately. Agreement can include two failing runs, so check
the run exits before landing.

The operator-held remote's `pre-receive` hook (BD-029 builds the fixture) reads the pushed
`refs/notes/fforest-ci` value from stdin and runs:

```bash
xtask ci verify-receipt --notes <new notes commit> <old> <new>
```

The update is refused with 240 unless every commit it adds to the first-parent chain has a passing receipt from a
host registered in `hosts.toml` at `<old>`, and every receipt in that commit's note binds the commit, its tree and
its Cargo.lock.

Each run keeps the stdout and stderr of every step, plus its receipt, under `target/ci/<commit>/run-<n>-<host>/`
(`n` counts the receipts already in the commit's note).

The main workspace test step sets `CARGO_TARGET_DIR` to the checkout's
`target/ci/tests-main` and `CARGO_BUILD_BUILD_DIR` to
`{workspace-root}/target/ci/tests-main`. Cargo resolves both to the
same location for the main build. Each nested fixture gets a separate
build directory even when its package name matches another fixture.
Cargo creates temporary integration test stores under the build directory.
On a worker with a separate build cache, put the checkout on storage that
the ledger admits. An unsupported filesystem still fails with 245.
The canonical xtask, ingest and planted fixtures keep their own build paths.

## Exercise the driver and the WP-00 hook

Run these ignored tests separately. Each invokes the full CI suite, which
would otherwise invoke the fixture again.

```bash
bash e2e/xtask_ci.sh --rch
bash e2e/wp00_exit.sh --rch
```

With `--rch` or `RCH_REQUIRE_REMOTE=1`, both scripts run committed HEAD
on a Linux x86-64 worker. They check the Git history bundle, committed
tracker, source tree and remote command. Without either option they use
the working files. The 20-step driver test uses two fixture identities
on one machine. The 14-step WP-00 test sends real notes to a temporary
bare repository and checks the pre-receive result for each candidate.
The registered dsr host pair still needs a separate run.

Each invocation prints its directory under `${E2E_LOG_DIR:-target/e2e}`.
Keep that directory's stdout, stderr and NDJSON together. The NDJSON in
the parent directory combines attempts and may include incomplete ones.
If a remote command is interrupted, inspect its wrapper with
`rch --json jobs show <wrapper-id>` before retrying. Neither script
automatically starts a second job.

## The xtask digest: canonical build and re-derivation

Every receipt binds the SHA-256 of the xtask binary that ran its steps, and `compare` treats it as a bound field.
After validating the checkout and host, `xtask ci` builds the canonical xtask with `cargo build -p xtask --locked` into
`target/ci/xtask` with `profile.dev.debug=0`, `strip=true` and `incremental=false`, `CARGO_ENCODED_RUSTFLAGS` set
to fixed flags (none from the environment or any cargo config) and `CARGO_INCREMENTAL`/`CARGO_BUILD_TARGET` removed. It
runs every xtask step with that binary and binds its digest. On Apple silicon macOS the fixed flags link with the
toolchain's `rust-lld` against `crates/xtask/src/ci/libSystem.tbd`, so the bytes do not depend on the installed Xcode.
If xtask starts using another system function, that build fails with `undefined symbol: <name>`; add the name to the
file. A plain dev build embeds its checkout and target paths
through debug info; the canonical build does not, so one tree builds the same bytes at any path (ci_e2e step
`canonical_xtask_is_path_independent`, with the planted `plain_dev_build_embeds_its_path` showing the plain build
does differ).

`xtask ci verify-receipt` re-derives the digest. For each commit it rebuilds the canonical xtask from a
`git archive` export kept under `<git dir>/fforest-ci/verify/<tree>/` (reused on later runs). Every receipt from a
registered host of the verifier's own os/arch whose toolchain is the verifier's must bind that digest, or the
update is refused with 240 naming both digests. A commit passes only with a passing receipt whose digest re-derived
there. Receipts from another os/arch or toolchain, or ones the rebuild failed for, are listed as not re-derivable and
do not count.

Limits:
- Off macOS, bytes still depend on the platform's linker and C runtime objects, so two hosts of one os/arch agree
  only when those match. When they don't, `compare` reports the xtask digest.
- The default branch's pre-receive host must be able to build xtask with the same toolchain as a passing receipt
  of its own os/arch.
- On this macOS machine, rch builds only on Linux workers and refuses a foreign artifact (RCH-E327). The one darwin
  worker, mminiold, failed with `mkdir: /data` on 2026-12-02. A local macOS `xtask ci` therefore needs a darwin
  worker or a local build, which is an owner decision.
