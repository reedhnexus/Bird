"""Resource replacements for BirdPlus 2.8.0. Preserve mod IDs and networking."""
import json
from io import BytesIO
from zipfile import ZipFile
from copy import copy
import re
import struct
from pathlib import Path
from rebrand_mods import cp, mark, label
from bird_badge import BADGE, badge_class

BRAND = Path(__file__).resolve().parent / 'brand'
WATERMARK = 'org/polyfrost/polyplus/client/gui/ClientWatermark.class'


def watermark(data):
    # Keep the existing scale, drag and alignment code. Only the bird occupies
    # space: the old 114.05-unit row included a gap and a 92-unit wordmark.
    pool = list(cp(data))
    words = {i:v for i,t,p,v in pool if t == 1}
    names = {i:words[int.from_bytes(v[:2], 'big')] for i,t,p,v in pool if t == 12}
    refs = {names[int.from_bytes(v[2:], 'big')]:i for i,t,p,v in pool if t == 10}
    def call(code, name):
        return struct.pack('>BH', code, refs[name])
    old = (call(184, b'getWatermarkAccentColor') + call(184, b'getWatermarkColor')
           + call(182, b'getArgb'))
    # JVM iconst_0 (no accent), iconst_m1 (opaque white), then nop padding.
    # Same offsets, stack shape and stack maps as the original style constructor.
    new = bytes([3, 2]) + bytes(7)
    widths = {struct.pack('>f',a):struct.pack('>f',b) for a,b in
              [(114.05262756347656,17.),(92.05262756347656,0.),(5.,0.)]}
    if old not in data and new in data and not any(t==4 and v in widths for i,t,p,v in pool):
        return data
    if data.count(old) != 1:
        raise ValueError("Unknown watermark style layout")
    buf = bytearray(data.replace(old,new))
    found = set()
    for _,tag,pos,value in pool:
        if tag == 4 and value in widths:
            buf[pos:pos+4] = widths[value]
            found.add(value)
    if found != set(widths):
        raise ValueError("Unknown watermark bounds")
    return bytes(buf)


def replacements(src):
    m = json.loads(src.read('fabric.mod.json'))
    if m['id'] not in ('oneconfig', 'polyplus'):
        raise ValueError('Unexpected mod')
    m['name'] = 'BirdPlus' if m['id']=='polyplus' else 'BirdConfig'
    m['description'] = m['name'] + ' for Bird Client.'
    out = {'fabric.mod.json':json.dumps(m,indent=2).encode(),
           m['icon']:(BRAND/'bird.png').read_bytes(),
           'MODIFICATIONS.txt':b'Bird Client, 2026-12-29. Display names and artwork adapted from Polyfrost. BirdPlus watermark uses a white icon only. Original licenses and credits retained.\n'}
    if m['id']=='oneconfig':
        # Settings and HUD panels resolve their default logo from a nested JAR.
        key = 'assets/oneconfig/brand/oneconfig-icon.svg'
        nested, = [n for n in src.namelist() if re.fullmatch(r'META-INF/jars/internal-[^/]+[.]jar',n)]
        data = src.read(nested)
        stream = BytesIO()
        with ZipFile(BytesIO(data)) as original:
            if original.read(key) == mark:
                out[nested] = data
                return out
            if any(n.upper().endswith(('.SF','.RSA','.DSA','.EC')) for n in original.namelist()):
                raise ValueError('Signed internal library')
            with ZipFile(stream,'w') as dest:
                for i in original.infolist():
                    dest.writestr(copy(i), mark if i.filename == key else original.read(i))
        with ZipFile(stream) as result:
            if result.testzip() or result.read(key) != mark:
                raise ValueError('Invalid internal library')
        out[nested] = stream.getvalue()
        return out
    out[WATERMARK] = watermark(src.read(WATERMARK))
    out[BADGE] = badge_class(src.read(BADGE))
    for file in ['logo.svg','footer-logo.svg']:
        out['assets/polyplus/mainmenu/'+file] = mark
    out['assets/polyplus/brand/oneclient.svg'] = (BRAND/'oneclient.svg').read_bytes()
    for file in ['badge.png','badge_head.png','badge_font.png']:
        out['assets/polyplus/textures/'+file] = (BRAND/file).read_bytes()
    for file in ['badge.png','badge_outline.png']:
        out['assets/polyplus/textures/nameplate/'+file] = (BRAND/('nameplate_'+file)).read_bytes()
    for pat in ('mark_*.png', 'word_*.png'):
        for f in BRAND.glob(pat):
            out['assets/polyplus/startup/'+f.name]=f.read_bytes()
    for n in src.namelist():
        if re.fullmatch(r'assets/polyplus/lang/[^/]+[.]json', n):
            d=json.loads(src.read(n))
            translated={k:re.sub(r'\b(?:OneClient|ONECLIENT)\b','Bird Client',v) if isinstance(v,str) else v for k,v in d.items()}
            if d!=translated:
                out[n]=json.dumps(translated,ensure_ascii=False,indent=2).encode()
    if not (out.keys()-{'MODIFICATIONS.txt'}) <= set(src.namelist()):
        raise ValueError("Unrecognized BirdPlus resource paths")
    return out
