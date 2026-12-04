#!/usr/bin/env bash
# Origin side of a §31.7 lift golden (B3D-WP-14-04, B3D-WP-14-60): run once per pin, outside every forestry
# workspace. `git archive` exports the lift row's pin from a FrankenSim clone, the origin crates are compiled from
# that export with the export's own rust-toolchain channel, and gen.rs writes origin.json to stdout. The script then
# writes generator.json {argv, toolchain, stdout_blake3, archive_tree} beside it.
#
# usage: FRANKENSIM_GIT_DIR=<clone holding the pin> bash crates/xtask/golden_gen/run.sh <L-01|L-02|L-03|L-04|L-05|L-06>
# The clone path is read from the environment so the recorded argv names no local path.
set -euo pipefail

lift=${1:?usage: FRANKENSIM_GIT_DIR=<clone> bash crates/xtask/golden_gen/run.sh <L-01|L-02|L-03|L-04|L-05|L-06>}
# The corpus lives in the lift's target crate (its directory under the repository root).
case "$lift" in
  L-01 | L-02 | L-03 | L-06) crate=crates/fforest-core ;;
  L-04) crate=crates/fforest-verify ;;
  L-05) crate=ingest/crates/fforest-geo ;;
  *) echo "run.sh: no generator for $lift" >&2; exit 2 ;;
esac
src=${FRANKENSIM_GIT_DIR:?FRANKENSIM_GIT_DIR names a FrankenSim clone holding the pin}
root=$(git rev-parse --show-toplevel)
here="$root/crates/xtask/golden_gen"
dir="$root/$crate/tests/golden/lift/$lift"
[ -f "$dir/inputs.json" ] || { echo "run.sh: $dir/inputs.json is missing (the forestry side draws it first)" >&2; exit 2; }

# The row's pin, read from registries/lifts.toml: the `rev` of the [[lift]] table whose id is $lift.
pin=$(awk -v id="\"$lift\"" '
  /^\[\[lift\]\]/ { inrow = 0 }
  $1 == "id" && $3 == id { inrow = 1 }
  inrow && $1 == "rev" { gsub(/"/, "", $3); print $3; exit }
' "$root/registries/lifts.toml")
[[ "$pin" =~ ^[0-9a-f]{40}$ ]] || { echo "run.sh: no full rev for $lift in registries/lifts.toml" >&2; exit 2; }

scratch=$(mktemp -d "${TMPDIR:-/tmp}/fforest-golden-gen.XXXXXX")
mkdir "$scratch/export" "$scratch/build"
# Only the members the build reads (the full tree is hundreds of MB); archive_tree still names the pin's whole tree.
git -C "$src" archive --format=tar "$pin" -- rust-toolchain.toml Cargo.toml crates/fs-rand/src \
  crates/fs-blake3/src crates/fs-math/src/det.rs crates/fs-math/src/det/extended.rs crates/fs-math/src/dd.rs \
  crates/fs-math/src/eft.rs crates/fs-math/src/payne.rs crates/fs-eproc/src/lib.rs crates/fs-eproc/src/bernoulli.rs \
  crates/fs-eproc/src/hardening.rs crates/fs-ivl/src/expansion.rs crates/fs-ivl/src/predicates.rs |
  tar -x -C "$scratch/export"
archive_tree=$(git -C "$src" rev-parse "$pin^{tree}")
toolchain=$(awk -F'"' '/^channel[[:space:]]*=/ { print $2; exit }' "$scratch/export/rust-toolchain.toml")
[ -n "$toolchain" ] || { echo "run.sh: the export has no rust-toolchain channel" >&2; exit 2; }

rc() { rustup run "$toolchain" rustc --edition 2024 -C opt-level=3 --out-dir "$scratch/build" "$@"; }
rc --crate-type rlib --crate-name philox "$scratch/export/crates/fs-rand/src/philox.rs"
rc --crate-type rlib --crate-name fs_blake3 "$scratch/export/crates/fs-blake3/src/lib.rs"
# L-02's five fs-math files (no dependencies), unchanged, under a crate root that declares only them.
printf 'pub mod dd;\npub mod det;\npub mod eft;\npub mod payne;\n' >"$scratch/export/crates/fs-math/src/l02_root.rs"
rc --crate-type rlib --crate-name fs_math "$scratch/export/crates/fs-math/src/l02_root.rs"
# L-04: fs-eproc's three files, unchanged, with its `conformal-hardening` feature on (as fforest-verify's default
# build has it) and the workspace version cargo would give `env!("CARGO_PKG_VERSION")`.
version=$(awk -F'"' '/^\[workspace\.package\]/ { ws = 1; next } /^\[/ { ws = 0 } ws && /^version[[:space:]]*=/ { print $2; exit }' \
  "$scratch/export/Cargo.toml")
[ -n "$version" ] || { echo "run.sh: the export has no workspace version" >&2; exit 2; }
CARGO_PKG_VERSION=$version rc --crate-type rlib --crate-name fs_eproc --cfg 'feature="conformal-hardening"' \
  -L "$scratch/build" --extern fs_math="$scratch/build/libfs_math.rlib" "$scratch/export/crates/fs-eproc/src/lib.rs"
# L-06: fs-rand whole and unchanged (qmc's Owen draws go through its own Stream), on the fs_math above (fs-rand reads
# only fs_math::det).
CARGO_PKG_VERSION=$version rc --crate-type rlib --crate-name fs_rand -L "$scratch/build" \
  --extern fs_math="$scratch/build/libfs_math.rlib" "$scratch/export/crates/fs-rand/src/lib.rs"
# L-05: fs-ivl's two lifted files, unchanged, under a crate root that declares only them (expansion reads fs_math::eft).
printf 'pub mod expansion;\npub mod predicates;\n' >"$scratch/export/crates/fs-ivl/src/l05_root.rs"
rc --crate-type rlib --crate-name fs_ivl -L "$scratch/build" --extern fs_math="$scratch/build/libfs_math.rlib" \
  "$scratch/export/crates/fs-ivl/src/l05_root.rs"
rc --crate-type bin --crate-name gen -L "$scratch/build" \
  --extern philox="$scratch/build/libphilox.rlib" --extern fs_blake3="$scratch/build/libfs_blake3.rlib" \
  --extern fs_math="$scratch/build/libfs_math.rlib" --extern fs_eproc="$scratch/build/libfs_eproc.rlib" \
  --extern fs_rand="$scratch/build/libfs_rand.rlib" --extern fs_ivl="$scratch/build/libfs_ivl.rlib" "$here/gen.rs"

"$scratch/build/gen" "$lift" "$dir/inputs.json" >"$dir/origin.json"
digest=$(b3sum --no-names "$dir/origin.json")
printf '{"archive_tree":"%s","argv":["bash","crates/xtask/golden_gen/run.sh","%s"],"stdout_blake3":"%s","toolchain":"%s"}' \
  "$archive_tree" "$lift" "$digest" "$toolchain" >"$dir/generator.json"
echo "run.sh: $lift at $pin (tree $archive_tree) on $toolchain: origin.json blake3 $digest; scratch $scratch" >&2
