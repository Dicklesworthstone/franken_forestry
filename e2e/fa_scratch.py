"""Run the FA CLI on disposable, simulated forestry data only. No registered pin."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stand_cash_fa import PIN, export_source, require


def sha(path):
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
        return digest.hexdigest()


def binaries(scratch):
    source, tree = export_source(scratch)
    target = scratch / "native"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_BUILD_DIR=str(target),
               CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    subprocess.run(["cargo", "build", "-j", "2", "--locked", "-p", "fa-cli", "--bin", "fa",
                    "-p", "fa-verify", "--bin", "fa-verify",
                    "--config", 'profile.dev.package."*".opt-level=0'],
                   cwd=source, env=env, check=True)
    programs = [target / "debug" / name for name in ("fa", "fa-verify")]
    tables = [source / "registries" / f"{name}.toml"
              for name in ("units", "conversion_laws", "rounding_laws", "exit_codes")]
    files = [*programs, *tables, source / "Cargo.lock", source / "rust-toolchain.toml"]
    manifest = dict(commit=PIN, tree=tree, profile="dev", sha256={p.name: sha(p) for p in files},
                    rustc=subprocess.check_output(["rustc", "-Vv"], cwd=source, text=True),
                    cargo=subprocess.check_output(["cargo", "-V"], cwd=source, text=True))
    return (*programs, manifest)
