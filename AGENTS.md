# Agent instructions for franken_forestry

The plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`; work items are the beads in `.beads/` (`br`, `bv --robot-*`).
`xtask` enforces the plan's structure. Main must stay green on it: one agent's red check blocks every gate record.

## Before every push to main

Run the static checks and fix every refusal they print:

```bash
for c in allowlist artifacts caps contracts crossings deny features formats generated layers licences names \
         refusals registries runtime-ids stack; do
  cargo run -q -p xtask -- check-$c >/dev/null 2>&1 || echo "check-$c failed: rerun it for the refusals"
done
cargo run -q -p xtask -- check-verbs --static
cargo run -q -p xtask -- check-close-reasons
```

(`check-lifts` and `check-pins` also need the network.) A check that fails because of your change is yours to fix
in the same push. Never edit a check or its registry merely to silence a refusal.

The rules these checks enforce are the ones most often broken:

- **No GitHub Actions** (ADR-SCOPE-05, check-allowlist 523). `.github/workflows/` stays empty unless the owner
  amends the ADR (OPEN-CI-1). CI is `xtask ci`, run by dsr on registered hosts.
- **Contracts** (§31.6, check-contracts 525). Every `CONTRACT.md` has exactly the nine level-two headings of
  `docs/templates/CONTRACT.md`, in order. Put a slice's notes under the heading it belongs to, as `###`. Never add
  another `##`.
- **Layers** (§31.5, check-layers 524). No import against the layer table. A same-layer import needs a
  `registries/layers.toml` `[[edge]]` row, and that row must agree with any order §31.5 states (for example,
  `market < contracts < woodflow`).
- **Dependencies** (§30.6; check-deny, check-licences, check-runtime-ids 518). A new external crate lands with its
  `franken-stack.lock`, `deny.toml` and licence rows, or it does not land.

## Beads and evidence

- Mark a bead `in_progress` when you start it.
- Close a bead only on retained evidence: `output=<blake3> command=[argv]` with the artifact in
  `docs/delivery/artifacts/<blake3>`, or `gate=<GateRecordId>`. Say what was not verified.
- Work that is genuinely incomplete stays open with a comment.

## Branch and worktree discipline

- **Work only in the primary checkout on `main`.** Never create or switch to a feature branch.
- **Never create, attach, or use any additional Git worktree for any reason.** This includes detached and
  temporary worktrees for tests, reviews, builds, or recovery. Never ask an agent or tool to create one.
- Keep `main` canonical and `master` identical to it, both locally and on `origin`. After the checks above, advance
  the local mirror without switching branches and push both refs together. If a ref has diverged, reconcile its
  commits on `main` and rerun the checks before retrying.

  ```bash
  git fetch --no-prune --no-tags . refs/heads/main:refs/heads/master &&
    git push --atomic origin main master
  ```

## Builds

On the owner's machines cargo is offloaded through `rch`. Do not route around it. Use `-j 2` on `cargo test` / `cargo clippy` / `cargo build` so `rch` admits builds within smaller worker slots.
