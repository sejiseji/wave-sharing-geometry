#!/usr/bin/env python3
"""Actual Pyxel 2.9.9 API dispatch and offline export benchmark, dummy driver only."""
import os
os.environ['SDL_AUDIODRIVER']='dummy'
os.environ['PYGAME_HIDE_SUPPORT_PROMPT']='1'
import pyxel,sys,time,wave,csv,hashlib
from statistics import median
from pathlib import Path
from time import perf_counter_ns
assert pyxel.VERSION=='2.9.9',pyxel.VERSION
pyxel.init(16,16,title='Synthetic sound API benchmark',headless=True)
# Only this isolated app's own test channel is silent; system volume/settings untouched.
pyxel.channels[3].gain=0.
# One short noise generator command, not a tune or music.
shape=('c2','n','3','f',5)
pyxel.sounds[0].set(*shape)
p=Path('results/test-noise.wav').resolve()
pyxel.sounds[2].pcm(str(p))
def set_note():pyxel.sounds[0].set(*shape);pyxel.play(3,0);pyxel.stop(3)
def play_note():pyxel.play(3,0);pyxel.stop(3)
def load_pcm():pyxel.sounds[2].pcm(str(p));pyxel.play(3,2);pyxel.stop(3)
def play_pcm():pyxel.play(3,2);pyxel.stop(3)
def elapsed(f,n):
    t=perf_counter_ns()
    for _ in range(n):f()
    return (perf_counter_ns()-t)/n/1000
def check(slot):
    pyxel.play(3,slot)
    a=pyxel.play_pos(3)
    pyxel.stop(3)
    return a
print('version',pyxel.VERSION,'dummy audio headless; immediate play_pos note/PCM',check(0),check(2))
# Compare same slot and same exact command/PCM, not note vs independently generated PCM quality.
funcs={'note_set+play+stop':set_note,'note_play+stop':play_note,'pcm_load+play+stop':load_pcm,'pcm_play+stop':play_pcm}
times={k:[] for k in funcs}
for r in range(7):
    order=list(funcs)
    order=order[r%4:]+order[:r%4]
    for k in order:times[k].append(elapsed(funcs[k],1000))
with open('results/engine-dispatch.csv','w') as f:
    w=csv.writer(f);w.writerow(['operation','median_us','min_us','max_us','calls_per_repeat','repeats'])
    for k,v in times.items():
        row=[k,median(v),min(v),max(v),1000,7];w.writerow(row);print(row)
# Native offline synth export for a single test noise, then PCM export of that waveform.
# No music, no recording hardware. Do not compare if sample contents differ.
s=pyxel.sounds[0]
s.save('results/native-noise.wav',0.12)
pyxel.sounds[4].pcm(str(Path('results/native-noise.wav').resolve()))
pyxel.sounds[4].save('results/native-noise-pcm.wav',0.12)
def read(path):
    with wave.open(path,'rb') as f:return f.getparams(),f.readframes(f.getnframes())
a,x=read('results/native-noise.wav');b,y=read('results/native-noise-pcm.wav')
print('offline native export params',a,b,'exact PCM',x==y,'sha256',hashlib.sha256(x).hexdigest(),hashlib.sha256(y).hexdigest())
# Native export applies gain, then loading and exporting that waveform applies gain again.
# Check preweighted input only when multiplying by 8 fits int16. No claim of actual playback equality.
from array import array
z=array('h');z.frombytes(x)
if sys.byteorder!='little':z.byteswap()
if max(map(abs,z))*8<=32767:
    z=array('h',(i*8 for i in z))
    if sys.byteorder!='little':z.byteswap()
    with wave.open('results/native-noise-preweighted.wav','wb') as f:
        f.setparams(a);f.writeframes(z.tobytes())
    pyxel.sounds[4].pcm(str(Path('results/native-noise-preweighted.wav').resolve()))
    pyxel.sounds[4].save('results/native-noise-pcm-adjusted.wav',0.12)
    b,y=read('results/native-noise-pcm-adjusted.wav')
    px=array('h');px.frombytes(x);py=array('h');py.frombytes(y)
    if sys.byteorder!='little':px.byteswap();py.byteswap()
    print('after input gain x8 compensation', x==y, 'max_sample_diff', max(abs(i-j) for i,j in zip(px,py)), 'different',sum(i!=j for i,j in zip(px,py)))
# This specific offline decoder/mixer truncates nonzero compensated samples toward zero.
# Try one raw input step of 8 further from zero and verify every sample; not a universal calibration.
if x!=y:
    z=array('h');z.frombytes(x)
    if sys.byteorder!='little':z.byteswap()
    if max(map(abs,z))*8+8<=32767:
        z=array('h',(8*i+(8 if i>0 else -8 if i<0 else 0) for i in z))
        if sys.byteorder!='little':z.byteswap()
        with wave.open('results/native-noise-calibrated.wav','wb') as f:
            f.setparams(a);f.writeframes(z.tobytes())
        pyxel.sounds[4].pcm(str(Path('results/native-noise-calibrated.wav').resolve()))
        pyxel.sounds[4].save('results/native-noise-pcm-calibrated.wav',0.12)
        b,y=read('results/native-noise-pcm-calibrated.wav')
        print('test-only calibration exact',x==y,hashlib.sha256(y).hexdigest())
if x==y and any(x):
    t1=[];t2=[]
    for i in range(5):
        order=[0,4] if i%2==0 else [4,0]
        for j in order:
            t=perf_counter_ns()
            for _ in range(20):pyxel.sounds[j].save('results/bench-temp.wav',0.12)
            z=(perf_counter_ns()-t)/20/1000
            assert read('results/bench-temp.wav')[1]==x
            (t1 if j==0 else t2).append(z)
    print('offline same-wave export us native/pcm',median(t1),median(t2),'includes disk; not live mixer')
    Path('results/bench-temp.wav').unlink(missing_ok=True)
else:
    print('offline synth vs PCM sample mismatch or silence: speed comparison not made.')
pyxel.stop()
