#![forbid(unsafe_code)]
//! Use the layer-T batch reader for the offline wedge rehearsal.

fn main() -> std::io::Result<()> {
    fforest_verify::gates::wedge_fixture::run_cli()
}
