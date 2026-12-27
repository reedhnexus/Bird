#!/usr/bin/env python3
"""Rebrand OneConfig (LGPL-3.0) and PolyPlus (GPL-3.0 + exception) JARs.
Only metadata and English language values change. Mod ids stay so dependencies resolve.
Usage: rebrand_mods.py <in.jar> <out.jar>"""
import json, re, sys, zipfile
src, dst = sys.argv[1:3]
NOTE = "Modified by Bird on 2026-12-27: renamed. Original work by Polyfrost; license unchanged."
with zipfile.ZipFile(src) as a, zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as z:
    for i in a.infolist():
        data = a.read(i)
        if i.filename == "fabric.mod.json":
            m = json.loads(data)
            plus = m["id"] == "polyplus"
            m["name"] = "BirdPlus" if plus else "BirdConfig"
            m["authors"] = ["Bird"]
            m["contributors"] = ["Polyfrost"]
            m["description"] = f"{m['name']}, based on {'PolyPlus' if plus else 'OneConfig'} by Polyfrost. {NOTE}"
            data = json.dumps(m, indent=2).encode()
        elif re.fullmatch(r"assets/(oneconfig|polyplus)/lang/en_us\.json", i.filename):
            d = json.loads(data)
            def fix(v):
                if not isinstance(v, str): return v
                v = re.sub(r"Poly\s?Plus|Poly\+", "BirdPlus", v)
                return re.sub(r"OneConfig|Bird Client", "BirdConfig", v)
            data = json.dumps({k: fix(v) for k, v in d.items()}, indent=2, ensure_ascii=False).encode()
        z.writestr(i, data)
    z.writestr("MODIFICATIONS.txt", NOTE + "\n")
