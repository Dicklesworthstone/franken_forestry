# Browser engine source

The website includes a compiled WebAssembly module. This download contains the
source and lockfile of the separate browser client, the field inputs its tests
use, and the licence. It depends on the six local FrankenForestry libraries
named in its manifest. There are no third-party Cargo dependencies in the client.

The library source comes from FrankenForestry commit
`64c66e9507af8eb549e6a47d102fe3e8d3325188`, except the road network library,
`fforest-landbase`, which comes from commit
`7728ec05f20a573432cce99dee9e55ed7d40c1e0`. That commit changes only the
library's road search, so that it answers long routes, and its tests. Keep the
client outside the forestry checkout. It has its own Cargo workspace and is not
a member of the M0 product graph.

## Rebuild

From the FrankenForestry repository, export the pinned libraries and their
compile-time inputs into an empty directory. The archive supplies only the
client and its data. No additional Git checkout is needed.

```sh
base=64c66e9507af8eb549e6a47d102fe3e8d3325188
roads=7728ec05f20a573432cce99dee9e55ed7d40c1e0
dest=$(mktemp -d)
unzip web/static/downloads/fforest-web-source.zip -d "$dest"
client="$dest/fforest-web"
git archive "$base" Cargo.toml Cargo.lock franken-stack.lock crates registries \
  corpus tests docs/delivery ingest/crates/fforest-ingest/tests \
  ':(exclude)crates/fforest-landbase' |
  tar -x -C "$client/forestry"
git archive "$roads" crates/fforest-landbase | tar -x -C "$client/forestry"
```

Keep the supplied client manifest and lockfile at the root. Place the
forestry export beneath it so Cargo can identify the libraries by their
relative paths and use their own workspace for inherited settings.
The Rust toolchain in that directory needs the `wasm32-unknown-unknown`
target. Run the client tests there and build the module with the same profile
as the website. The Cargo commands below are for a standard Rust installation.
On the owner's machines run Cargo through RCH. Its source transfer must include
`crates/fforest-landbase/src/coverage`, which contains Rust source. Check
that the export's transfer exclusions do not drop `coverage/`. You can
compile and compare with `FFOREST_WEB_ENGINE="$client" bun run wasm --rebuild`
from the website directory once that export is configured.

```sh
(
  cd "$client" &&
  cargo test -j 2 --offline --locked --release --manifest-path Cargo.toml -p fforest-web &&
  cargo rustc -j 2 --offline --locked --release -Z trim-paths \
    --config 'profile.release.trim-paths="object"' --target wasm32-unknown-unknown \
    --manifest-path Cargo.toml -p fforest-web --lib
)
cd web
bun run wasm "$client/target/wasm32-unknown-unknown/release/fforest_web.wasm"
```

Cargo’s path trimming keeps local library locations out of the module.
Use the pinned nightly on Linux x86-64 for the reference build. The last
step runs Binaryen’s `wasm-opt` and compares the result with the distributed
module. Use version 125 for the byte comparison. An ordinary
website build uses the verified module in `web/wasm` directly.
