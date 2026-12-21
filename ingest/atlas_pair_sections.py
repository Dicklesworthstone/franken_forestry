"""Publish each second 3DEP point sample separately and optionally audit every source return."""
import argparse
import base64
from collections import Counter
from hashlib import sha256
from pathlib import Path
import sys

from pyproj import Transformer

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_payload import decode, encode
from atlas_verify import checked, index, require, sha
from atlas_verify_pairs import RELEASE, SELECTION, inventory
from atlas_verify_sections import ALBERS, activity
from lidar_points import Clips, pack
from lidar_report import bins
from lidar_sections import read_section
from lidar_surfaces import write
from treatment_history_report import tabulate


def run(base, *, replay=False, audit=False):
    original = base/"structure"
    root = original/"second-survey"
    registry = inventory(original, RELEASE)
    selection = checked(root/"selection.json", SELECTION)
    rows = index(root/"surveys.csv")
    folder = root/"samples"
    if not replay:
        folder.mkdir(exist_ok=True)
    require(selection["targets"].keys() == rows.keys() == registry["views"].keys()
            == {f.stem for f in (root/"sections").glob("*.npz") if not f.name.startswith("._")},
            "Missing or unexpected second survey")
    transform = Transformer.from_crs(3857, ALBERS, always_xy=True)
    profiles, entries, counts = [], {}, Counter()
    inventory_hash = sha256()

    def save(path, raw):
        if replay:
            require(path.is_file(), "Missing retained file")
        write(path, raw)
        return dict(bytes=len(raw), sha256=sha256(raw).hexdigest())

    with Clips(root) as clips:
        for i, key in enumerate(sorted(rows), 1):
            row = rows[key]
            path = root/"sections"/(key+".npz")
            pin = sha(path)
            source, clip = row["second_sha256"], row["clip_sha256"]
            require(source == sha(root/"surfaces"/path.name), "Different second surface")
            profile, arrays = read_section(path, source, clip)
            require(sum(profile["first"]) == int(row["first_normalized"]), "Different second first returns")
            profiles.extend(bins(dict(key=key, profile=profile)))
            raw = (" ".join((key, clip, source, pin))+"\n").encode("ascii")
            if audit:
                actual, proof = activity(clips.db, root, key, transform)
                require(proof == raw, "Different return audit identity")
                counts.update(actual)
            else:
                counts.update(eligible=profile["eligible"], sampled=profile["sampled"])
            inventory_hash.update(raw)
            meta = dict(id=key, surface=source, clip=clip, section=pin, profile=profile,
                        survey=row["second_name"], work_unit=int(row["second"]),
                        start=row["second_start"], end=row["second_end"])
            body = encode(meta, arrays)
            header, data = decode(body)
            require(header == meta and arrays.keys() == data.keys() and
                    all(arrays[k].tobytes() == data[k].tobytes() for k in arrays), "Different survey samples")
            script = b'window.secondPoints("'+key.encode()+b'","'+base64.b64encode(body)+b'");\n'
            info = save(folder/(key+".js"), script)
            entries[key] = dict(**info, packet_sha256=sha256(body).hexdigest(), section_sha256=pin,
                                eligible=profile["eligible"], sampled=profile["sampled"])
            if i % 10 == 0 or i == len(rows):
                print("Second point views", i, "of", len(rows), "sampled", counts["sampled"], flush=True)
    require({f.stem for f in folder.glob("*.js") if not f.name.startswith("._")} == rows.keys(),
            "Unexpected point script")
    if audit:
        require(counts["buffered"] == registry["buffered_memberships"], "Unaccounted second returns")
    hist = save(root/"height-profiles.csv", tabulate(profiles))
    manifest = dict(views=entries, surveys=RELEASE, ordered_sha256=inventory_hash.hexdigest(),
                    products={"height-profiles.csv": hist})
    stamp = save(root/"samples.json", pack(manifest)+b"\n")
    print("Point membership totals", dict(counts))
    print("Ordered activity, clip, surface, section SHA-256", inventory_hash.hexdigest())
    print("Second section inventory", stamp["sha256"], "replay", replay, "source audit", audit)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--replay", action="store_true")
    parser.add_argument("--audit", action="store_true", help="Verify the displayed returns directly against raw clips")
    run(**vars(parser.parse_args()))
