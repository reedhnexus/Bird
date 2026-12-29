"""Fetch missing build inputs for the compact source package only."""
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.request import urlopen
from rebrand_mods import build

def restore(assets):
    pins = json.loads((assets / "bird-versions.json").read_text(encoding="utf-8"))
    for version, line in [("1.21.11","1.21.11"), ("26.4.1","26.4")]:
        for component in ("config", "plus"):
            dest = assets / f"bird{component}-{line}.jar"
            if dest.exists():
                continue
            spec = pins[version][component]
            print("Preparing", dest.name, flush=True)
            with TemporaryDirectory(dir=assets) as directory:
                original = Path(directory) / "input.jar"
                staged = Path(directory) / dest.name
                digest = hashlib.sha512()
                with urlopen(spec["url"], timeout=120) as response, original.open("wb") as output:
                    while chunk := response.read(1048576):
                        digest.update(chunk)
                        output.write(chunk)
                        if output.tell() > spec["size"]:
                            raise ValueError("Unexpected input size")
                if original.stat().st_size != spec["size"] or digest.hexdigest() != spec["sha512"]:
                    raise ValueError(f"Invalid build input for {dest.name}")
                build(original, staged)
                staged.replace(dest)

if __name__ == "__main__":
    restore(Path(__file__).resolve().parents[1] / "packages/birdclient_core/assets")
