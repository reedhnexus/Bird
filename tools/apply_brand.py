"""Update the bundled BirdPlus artwork before building the launcher."""
from pathlib import Path
from zipfile import ZipFile
from tempfile import TemporaryDirectory
from copy import copy
import re
import json

tools = Path(__file__).resolve().parent
assets = tools.parent / 'packages/birdclient_core/assets'
from brand_assets import replacements

def apply(path):
    with TemporaryDirectory(dir=path.parent) as tmp:
        output = Path(tmp)/path.name
        with ZipFile(path) as src:
            if json.loads(src.read("fabric.mod.json")).get("id") != ("polyplus" if path.name.startswith("birdplus-") else "oneconfig"):
                raise SystemExit("Not a BirdPlus bundle: " + str(path))
            art = replacements(src)
            if not art.keys() <= set(src.namelist()):
                raise SystemExit('Unexpected BirdPlus version: '+str(path))
            if all(src.read(n)==d for n,d in art.items()):
                print("Already branded", path.name)
                return
            with ZipFile(output,'w') as dst:
                for i in src.infolist():
                    dst.writestr(copy(i),art[i.filename] if i.filename in art else src.read(i))
            with ZipFile(output) as dst:
                if dst.testzip() or src.namelist()!=dst.namelist():
                    raise ValueError('Invalid archive')
                for n in dst.namelist():
                    if dst.read(n)!=(art[n] if n in art else src.read(n)):
                        raise ValueError(n)
        output.replace(path)
        print('Verified',path.name)

def bundles(folder):
    # Include every version embedded by the launcher, plus newly supplied builds.
    registry = folder.parent / "src/game/bird_mods.rs"
    required = set(re.findall(r'assets/(birdplus-[^"/]+[.]jar)', registry.read_text(encoding="utf-8")))
    found = {p.name: p for p in folder.glob("birdplus-*.jar") if p.is_file()}
    missing = required - found.keys()
    if missing:
        raise SystemExit("Missing bundled mods: " + ", ".join(sorted(missing)))
    if not found:
        raise SystemExit("No BirdPlus bundles in " + str(folder))
    return sorted(found.values())


if __name__ == "__main__":
    from restore_inputs import restore
    restore(assets)
    for jar in bundles(assets) + sorted(assets.glob("birdconfig-*.jar")):
        apply(jar)
