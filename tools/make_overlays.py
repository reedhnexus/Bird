"""Generate deterministic copy/literal recipes for the exact catalog JARs.
Run with a directory holding plus-<version>.jar and config-<version>.jar.
Only modified entries and ZIP directory metadata are stored in the recipes.
"""
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
from copy import copy
from io import BytesIO
import hashlib, json, struct, sys
from brand_assets import replacements

ROOT = Path(__file__).resolve().parents[1] / 'packages/birdclient_core/assets'


def recipe(source):
    stream = BytesIO()
    patches = bytearray()
    def record(at, size, literal):
        patches.extend(struct.pack('<III',at,size,len(literal)))
        patches.extend(literal)
    with ZipFile(BytesIO(source)) as src, ZipFile(stream,'w') as dst:
        updates = replacements(src)
        items = sorted(src.infolist(),key=lambda i:i.header_offset)
        begin = 0
        for i,item in enumerate(items):
            name = item.filename
            if name not in updates:
                info = copy(item)
                info.header_offset = stream.tell()+item.header_offset-begin
                dst.filelist.append(info)
                dst.NameToInfo[name] = info
                continue
            end = item.header_offset
            stream.write(source[begin:end])
            dst.start_dir = stream.tell()
            pos = stream.tell()
            dst.writestr(ZipInfo(name), updates.pop(name), compress_type=ZIP_DEFLATED)
            record(begin,end-begin,stream.getvalue()[pos:])
            begin = items[i+1].header_offset if i+1<len(items) else src.start_dir
        stream.write(source[begin:src.start_dir])
        dst.start_dir = stream.tell()
        final = stream.tell()
        for name, data in updates.items():
            dst.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
    result = stream.getvalue()
    record(begin,src.start_dir-begin,result[final:])
    with ZipFile(BytesIO(result)) as verify:
        if verify.testzip() is not None or len(verify.namelist())!=len(set(verify.namelist())):
            raise ValueError('Invalid output')
        for name,data in replacements(verify).items():
            if verify.read(name)!=data:
                raise ValueError(name)
    return patches, result


if __name__ == '__main__':
    registry = ROOT/'bird-versions.json'
    pins = json.loads(registry.read_text())
    dest = ROOT/'overlays'
    dest.mkdir(exist_ok=True)
    for version, builds in pins.items():
        if version in ('1.21.11','26.4.1'):
            continue
        for name in ('config','plus'):
            info = builds[name]
            stem = f'{name}-{version}'
            data = (Path(sys.argv[1])/(stem+'.jar')).read_bytes()
            if hashlib.sha512(data).hexdigest()!=info['sha512']:
                raise ValueError(stem)
            patch, result = recipe(data)
            info['bird_sha512']=hashlib.sha512(result).hexdigest()
            info['bird_size']=len(result)
            (dest/(stem+'.bin')).write_bytes(patch)
            print(stem, len(patch),len(result),flush=True)
    registry.write_text(json.dumps(pins,indent=2)+'\n')
