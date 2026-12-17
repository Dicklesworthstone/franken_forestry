"""Display the reviewed Week-1 population. No network, role or payload access."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import manifest

ROOT = Path(__file__).resolve().parents[2]


def diagnostic(root=ROOT):
    selection = root / "docs/delivery/m0_week1_selection.md"
    registry = root / "registries"
    return manifest.reconcile(manifest.load_manifest(registry / "m0_week1_mirror.toml"),
                     manifest.load_selection(selection), selection, registry / "sources.toml",
                     registry / "resolvers.toml", root / "docs/delivery/data/source_consumers.csv")


if __name__ == "__main__":
    try:
        result = diagnostic()
    except (manifest.RegistryError, OSError, ValueError) as exc:
        result = dict(problems=[str(exc)], missing=sorted(manifest.LAUNCH), bindings=[])
    print(json.dumps(result, sort_keys=True))
    raise SystemExit(8 if result["problems"] else 0)
