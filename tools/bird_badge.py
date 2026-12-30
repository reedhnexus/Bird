"""Scope the visual indicator to the current Bird session, leaving social APIs alone."""
from struct import pack, unpack_from
from rebrand_mods import cp

BADGE = 'org/polyfrost/polyplus/client/PolyPlusBadge.class'
PLATFORM = 'org/polyfrost/polyplus/client/utils/ClientPlatform'
CATALOG = 'org/polyfrost/polyplus/client/cosmetics/CosmeticCatalog'
HELPER = 'birdLocalBadge'
DESC = '(L' + CATALOG + ';Ljava/util/UUID;)Z'


def u2(num):
    return pack('>H', num)


def number(data, offset):
    return unpack_from('>H', data, offset)[0]


def badge_class(data):
    # Keep existing code sizes and stack maps. Redirect only the three badge
    # calls, not the catalog query used by emotes and other integrations.
    pool = list(cp(data))
    utf = {i: v for i,t,p,v in pool if t == 1}
    if HELPER.encode() in utf.values():
        return data
    classes = {i: utf[number(v,0)] for i,t,p,v in pool if t == 7}
    names = {i: (utf[number(v,0)],utf[number(v,2)]) for i,t,p,v in pool if t == 12}
    refs = {(t,classes[number(v,0)],*names[number(v,2)]):i for i,t,p,v in pool if t in (9,10)}
    old = b'\xb6' + u2(refs[10,CATALOG.encode(),b'isPolyPlusUser',b'(Ljava/util/UUID;)Z'])
    debug = b'\xb2' + u2(refs[9,BADGE[:-6].encode(),b'DEBUG_FORCE',b'Z'])
    _,tag,pos,value = pool[-1]
    start = pos + len(value) + (2 if tag == 1 else 0)
    extra = []
    def add(tag, payload):
        idx = number(data,8) + len(extra)
        extra.append(bytes([tag]) + payload)
        return u2(idx)
    def text(s):
        return add(1,u2(len(s)) + s.encode('ascii'))
    def ref(tag,owner,name,desc):
        return add(tag,owner+add(12,text(name)+text(desc)))
    platform = add(7,text(PLATFORM))
    instance = ref(9,platform,'INSTANCE','L'+PLATFORM+';')
    local = ref(10,platform,'localPlayerUuid','()Ljava/util/UUID;')
    eq = ref(10,add(7,text('java/util/UUID')),'equals','(Ljava/lang/Object;)Z')
    name, desc = text(HELPER), text(DESC)
    call = b'\xb8' + add(10,data[start+2:start+4] + add(12,name+desc))
    # A remote UUID must equal Minecraft's actual local profile UUID.
    code = b'\xb2'+instance+b'\xb6'+local+b'\x2b\xb6'+eq+b'\xac'
    body = pack('>HHI',2,2,len(code)) + code + bytes(4)
    method = u2(0x100a)+name+desc+u2(1)+text('Code')+pack('>I',len(body))+body
    buf = bytearray(data)
    at = start+8+2*number(data,start+6)
    seen = set()
    for methods in (False,True):
        count_at = at
        count = number(data,at)
        at += 2
        for _ in range(count):
            member = utf[number(data,at+2)]
            attrs = number(data,at+6)
            at += 8
            for _ in range(attrs):
                attr = utf[number(data,at)]
                size = unpack_from('>I',data,at+2)[0]
                if methods and attr == b'Code' and member in (b'shouldBadge', b'shouldBadgeTab'):
                    begin = at+14
                    end = begin+unpack_from('>I',data,at+10)[0]
                    block = data[begin:end]
                    if block.count(old) != (1 if member == b'shouldBadge' else 2) or block.count(debug)!=1:
                        raise ValueError('Unexpected badge code layout')
                    buf[begin:end] = block.replace(old,call).replace(debug,b'\x03\x00\x00')
                    seen.add(member)
                at += size+6
    if len(seen)!=2:
        raise ValueError('Missing player indicator method')
    buf[count_at:count_at+2] = u2(count+1)
    buf[at:at] = method
    buf[8:10] = u2(number(data,8)+len(extra))
    buf[start:start] = b''.join(extra)
    return bytes(buf)
