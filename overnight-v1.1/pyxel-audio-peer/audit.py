"""Independent scalar integer oracle. No audio output, game import or playback."""
import sys
sys.dont_write_bytecode=True
import importlib.util
from pathlib import Path
import wave, struct, hashlib, random
from collections import Counter
p=Path('../pyxel-audio-profile')
spec=importlib.util.spec_from_file_location('trial',p/'synthesis.py')
m=importlib.util.module_from_spec(spec);sys.modules['trial']=m;spec.loader.exec_module(m)
def oracle(k):
    # Different loop order: each output independently evaluates valid taps.
    length=k.base.length
    state=k.base.seed%2**32
    seq=[]
    for i in range(length):
        state=(state*1664525+1013904223)%2**32
        y=((state//65536)-32768)//8 if k.base.kind=='noise' else (4096 if i<8 else -2048 if i<24 else 0)
        seq.append(y*(length-i)//length)
    out=[]
    for t in range(length+163):
        value=sum(seq[t-d]*a for d,a in [(0,256),(7,60),(19,-41),(37,31),(71,-15),(113,11),(163,9)] if 0<=t-d<length)
        out.append(min(32767,max(-32768,(k.gain*value)//65536)))
    return struct.pack('<'+'h'*len(out),*out)
random.seed(20261229)
tests=[m.Effect(m.Base(kind,seed,length),gain)
       for kind in ['noise','pulse'] for seed in [0,1,123,124]
       for length in [8,64,1024] for gain in [-512,0,256,512]]
tests +=[m.Effect(m.Base('noise',random.randrange(2**32),random.randrange(8,4097)),random.randrange(-512,513)) for _ in range(24)]
count=0
bank=m.factor_init(tests); full=m.full_init(tests)
for k in tests:
    expected=oracle(k)
    assert expected==m.render(k)==m.scale(bank[k.base],k.gain)==full[k]
    count+=len(expected)//2
print('oracle effects',len(tests),'samples',count,'exact',True)
# Raw PCM equality is meaningful only for files with equal sample format.
def wave_(name):
    with wave.open(str(p/'results'/name),'rb') as f:
        par=f.getparams(); b=f.readframes(f.getnframes())
    assert par[:4]==(1,2,22050,2646) and len(b)==2*par.nframes
    return b,struct.unpack('<'+'h'*par.nframes,b)
a,x=wave_('native-noise.wav')
b,y=wave_('native-noise-pcm-adjusted.wav')
assert max(abs(v) for v in x)==1218
assert max(abs(i-j) for i,j in zip(x,y))==1
assert sum(i!=j for i,j in zip(x,y))==2627
c,z=wave_('native-noise-pcm-calibrated.wav');assert a==c
pre,w=wave_('native-noise-calibrated.wav')
assert all(j==(8*i+(8 if i>0 else -8 if i<0 else 0)) for i,j in zip(x,w))
assert max(map(abs,w))<32767
print('native file / gain compensation / calibration',len(x),'samples; 1LSB mismatch count',sum(i!=j for i,j in zip(x,y)),'calibrated exact',a==c,'max_abs_preweighted',max(map(abs,w)),'sha256',hashlib.sha256(a).hexdigest())
