import zipfile, re, struct


def cp(d):
    p = 10
    i = 1
    while i < int.from_bytes(d[8:10], "big"):
        t = d[p]
        p += 1
        if t == 1:
            n = int.from_bytes(d[p : p + 2], "big")
            yield i, t, p, d[p + 2 : p + 2 + n]
            p += 2 + n
        else:
            n = {
                3: 4,
                4: 4,
                5: 8,
                6: 8,
                7: 2,
                8: 2,
                9: 4,
                10: 4,
                11: 4,
                12: 4,
                15: 3,
                16: 2,
                17: 4,
                18: 4,
                19: 2,
                20: 2,
            }[t]
            yield i, t, p, d[p : p + n]
            p += n
        i += 1 + (t in (5, 6))


from pathlib import Path
import json, sys

ROOT = Path(__file__).resolve().parents[1]
NOTE = "Modified by Bird on 2026-12-28: menu artwork, labels and display names. Original work by Polyfrost; licenses unchanged."


def label(s):
    return re.sub(
        r"\b(?:ONECLIENT|OneClient|OneConfig|PolyPlus)\b|Poly\+(?!\w)",
        lambda m: {
            "ONECLIENT": "BIRD",
            "OneClient": "Bird",
            "OneConfig": "BirdConfig",
        }.get(m[0], "BirdPlus"),
        s,
    )


def patch_class(name, data):
    # Change CONSTANT_String references only. Never rewrite identifiers, descriptors or Kotlin metadata.
    if not re.search(b"OneClient|ONECLIENT|PolyPlus|OneConfig|Poly\\+", data):
        return data
    if not (
        "/gui/" in name
        or "/ui/" in name
        or name.endswith(
            (
                "Config.class",
                "WindowTitle.class",
                "BadMods.class",
                "JvmAdvisor.class",
                "StartupTimeNotice.class",
                "RedirectPage.class",
                "OneConfigIntegration.class",
                "ServiceStatus.class",
                "StatusPage.class",
                "VanillaMenuButton.class",
            )
        )
    ):
        return data
    pool = list(cp(data))
    values = {i: v for i, t, p, v in pool if t == 1}
    count = int.from_bytes(data[8:10], "big")
    end = pool[-1][2] + len(pool[-1][3]) + (2 if pool[-1][1] == 1 else 0)
    out = bytearray(data[:end])
    for i, t, p, v in pool:
        if t != 8:
            continue
        raw = values[int.from_bytes(v, "big")]
        if (
            raw.startswith((b"PolyPlus/", b"OneConfig/", b"PolyPlus-", b"OneConfig-"))
            or b".kt" in raw
            or b"://" in raw
            or b".class" in raw
            or b"org/" in raw
        ):
            continue
        if raw == b"ONECLIENT" and not name.endswith("Kt.class"):
            continue
        new = label(raw.decode("latin1")).encode("latin1")
        if new == raw:
            continue
        out[p : p + 2] = struct.pack(">H", count)
        out.extend(struct.pack(">BH", 1, len(new)) + new)
        count += 1
    out[8:10] = struct.pack(">H", count)
    return bytes(out) + data[end:]


def svg(box, path):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {box}" width="{box.split()[0]}" height="{box.split()[1]}"><path fill="white" fill-rule="evenodd" d="{path}"/></svg>'.encode()


mark = svg(
    "100 100",
    "M0 6L43 22L64 48L47 15L72 32L78 28L100 38L83 41L66 63L6 95L35 66L0 82L46 55L29 48Z M77 33L80 34L78 36Z",
)
word = svg(
    "159 19",
    "M1 0H25Q38 0 32 9Q41 19 25 19H1Z M8 4V7H24Q28 5 24 4Z M8 11V15H25Q30 13 25 11Z M48 0H56V19H48Z M72 0H98Q115 2 103 12L113 19H102L93 13H80V19H72Z M80 4V9H97Q104 6 97 4Z M124 0H145Q159 0 159 10Q159 19 145 19H124Z M132 4V15H144Q151 15 151 10Q151 4 144 4Z",
)


def build(src, dst):
    assert Path(src).resolve() != Path(dst).resolve()
    with zipfile.ZipFile(src) as a, zipfile.ZipFile(dst, "w") as z:
        icon = json.loads(a.read("fabric.mod.json"))["icon"]
        for i in a.infolist():
            n = i.filename
            if n == "MODIFICATIONS.txt":
                continue
            d = a.read(i)
            if n == "fabric.mod.json":
                m = json.loads(d)
                m["name"] = {"oneconfig": "BirdConfig", "polyplus": "BirdPlus"}[m["id"]]
                m["description"] = m["name"] + ". " + NOTE
                d = json.dumps(m, indent=2).encode()
            elif n == icon:
                d = (ROOT / "branding/Bird.png").read_bytes()
            elif n in (
                "assets/polyplus/mainmenu/logo.svg",
                "assets/polyplus/mainmenu/footer-logo.svg",
            ):
                d = mark
            elif n == "assets/polyplus/brand/oneclient.svg":
                d = word
            elif re.fullmatch(r"assets/(oneconfig|polyplus)/lang/.*\.json", n):
                d = json.dumps(
                    {
                        k: label(v) if isinstance(v, str) else v
                        for k, v in json.loads(d).items()
                    },
                    ensure_ascii=False,
                    indent=2,
                ).encode()
            elif n.endswith(".class"):
                d = patch_class(n, d)
            z.writestr(i, d)
        z.writestr("MODIFICATIONS.txt", NOTE + "\n")


if __name__ == "__main__":
    build(*sys.argv[1:])
