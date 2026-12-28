#!/usr/bin/env python3
"""Fetch ONLY two named PCM impulse response entries from official QMUL ZIP.
Private noncommercial research. Never downloads any musical audio.
External data are explicitly excluded from git.
"""
import hashlib,struct,zlib,urllib.request
from pathlib import Path
URL="https://isophonics.net/files/irs/greathallOmni.zip"
SIZE=70938816
ETAG='"6ad8d4fb-43a70c0"'
OUT=Path("data-local")
WANTED={
    "Omni/x06y06.wav":"0a44d55024fb41345b99111c282cc2ce26437405de8566fade56883e2bd93ad2",
    "Omni/x06y07.wav":"fb462f12db8b451f8f3387ef28c14358ed3a63fbc21dada85eb203b1f4a91c79",
}
def get(lo,hi):
    req=urllib.request.Request(URL,headers={"Range":f"bytes={lo}-{hi}","Accept-Encoding":"identity","If-Match":ETAG})
    with urllib.request.urlopen(req,timeout=20) as r:
        assert r.status==206 and r.headers["Content-Range"]==f"bytes {lo}-{hi}/{SIZE}"
        assert r.headers["ETag"]==ETAG
        b=r.read(hi-lo+2)
        assert len(b)==hi-lo+1
        return b
def main():
    OUT.mkdir(exist_ok=True)
    tail=get(SIZE-65536,SIZE-1)
    eocd=tail.rfind(b"PK\x05\x06")
    _,disk,cd_disk,n_disk,n,cd_n,cd_at,comment=struct.unpack_from("<4s4H2IH",tail,eocd)
    assert disk==cd_disk==0 and n_disk==n and cd_at>=SIZE-len(tail) and n==172
    p=cd_at-(SIZE-len(tail));entries={}
    for _ in range(n):
        e=struct.unpack_from("<4s6H3I5H2I",tail,p)
        assert e[0]==b"PK\x01\x02"
        name=tail[p+46:p+46+e[10]].decode()
        entries[name]=e;p+=46+e[10]+e[11]+e[12]
    for name,sha in WANTED.items():
        e=entries[name]
        offset=e[-1];size=e[8]
        # Header prefix sufficient for name + optional extra; then fetch
        # only the precise compressed payload.
        head=get(offset,offset+29)
        f=struct.unpack("<4s5H3I2H",head)
        assert f[0]==b"PK\x03\x04" and e[4]==8
        nm=get(offset+30,offset+30+f[-2]-1)
        assert nm.decode()==name
        start=offset+30+f[-2]+f[-1]
        b=get(start,start+size-1)
        raw=zlib.decompress(b,-15)
        assert len(raw)==e[9] and zlib.crc32(raw)==e[7]
        assert hashlib.sha256(raw).hexdigest()==sha
        (OUT/Path(name).name).write_bytes(raw)
        print(name,len(raw),sha)
if __name__=="__main__":main()
