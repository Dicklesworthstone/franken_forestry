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

## Known gap: the xtask digest across hosts

Every receipt binds the SHA-256 of the running xtask binary, and `compare` treats it as a bound field. Two hosts
agree on it only when they build byte-identical xtask binaries: the same os/arch and toolchain, and a build that does
not embed its checkout path. A plain `cargo run` debug build does embed it (observed in the BD-021 e2e: the running
binary and one rebuilt from the clone differ). Until a reproducible build recipe exists, register a build host with the
local host's os/arch and expect `compare` to report the xtask digest when checkout paths differ. `verify-receipt`
checks the digest's form but does not rebuild xtask to re-derive it (BD-021 stays open for that clause).
