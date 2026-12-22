"""Writes the timber sale calculator to stdout as a zip, for people without git.

The same files give the same bytes on every machine.
"""

import io
from pathlib import Path
import sys
import zipfile


root = Path(__file__).resolve().parents[2]
tool = root / "tools/timber_sale"
files = {path.relative_to(tool).as_posix(): path for path in tool.rglob("*") if path.suffix in (".py", ".csv", ".json", ".md")}
files["LICENSE"] = root / "LICENSE"
data = io.BytesIO()
with zipfile.ZipFile(data, "w", zipfile.ZIP_DEFLATED) as kit:
    for name in sorted(files):
        entry = zipfile.ZipInfo(f"timber_sale/{name}")
        entry.compress_type = zipfile.ZIP_DEFLATED
        entry.create_system = 3
        entry.external_attr = 0o100644 << 16
        kit.writestr(entry, files[name].read_bytes())
sys.stdout.buffer.write(data.getvalue())
