#!/usr/bin/env python3
"""Actual compressed byte streams; reversible for the supplied pixels if verified.
Neither zlib nor VWS are a standardized video codec baseline.
"""
import pathlib,zlib,hashlib,csv,math,time
P=pathlib.Path(__file__).resolve().parent/'results'; n=64*48
ref=(P/'reference.gray').read_bytes(); shared=(P/'shared.gray').read_bytes(); overlay=(P/'overlay.gray').read_bytes(); packet=(P/'clip.vws').read_bytes()
def delta(a):
 return a[:n]+bytes((x-y)&255 for x,y in zip(a[n:],a))
def undelta(a):
 o=bytearray(a[:n]);
 for i in range(n,len(a)):o.append((a[i]+o[i-n])&255)
 return bytes(o)
def diff(a,b):return bytes((x-y)&255 for x,y in zip(a,b))
def restore(b,r):return bytes((x+y)&255 for x,y in zip(b,r))
def enc(name,a):
 t=time.perf_counter();z=zlib.compress(a,9);tm=(time.perf_counter()-t)*1000;(P/name).write_bytes(z);assert zlib.decompress(z)==a;return z,tm
rows=[]
def row(name,b,original,decoded,ms=0.,note=''):
 assert len(decoded)==len(original);mse=sum((a-b)**2 for a,b in zip(original,decoded))/len(original);rows.append([name,b,len(original),sum(a!=b for a,b in zip(original,decoded)),max(abs(a-b) for a,b in zip(original,decoded)),mse,'inf' if mse==0 else 10*math.log10(255**2/mse),ms,note])
for lab,a in [('reference',ref),('overlay',overlay)]:
 row(lab+' raw',len(a),a,a,note='external fixed dimensions/fps')
 z,t=enc(lab+'.raw.zlib',a);row(lab+' zlib raw',len(z),a,zlib.decompress(z),t,'external fixed dimensions/fps')
 z,t=enc(lab+'.delta.zlib',delta(a));row(lab+' zlib frame delta',len(z),a,undelta(zlib.decompress(z)),t,'external fixed dimensions/fps')
 row(lab+' event packet only',len(packet),a,shared,note='known model+decoder+events, no raster inference')
 z,t=enc(lab+'.event-residual.zlib',diff(a,shared));decoded=restore(shared,zlib.decompress(z));assert decoded==a;row(lab+' event packet + zlib residual',len(packet)+len(z),a,decoded,t,'event model plus exact residual, decoder known')
with (P/'byte-comparison.csv').open('w',newline='') as f:
 w=csv.writer(f);w.writerow(['method','bytes','raw_bytes','mismatched_pixels','max_abs_pixel_error','mse','psnr_db','zlib_encode_ms','scope']);w.writerows(rows)
for r in rows:print(r[:7],r[-1])
print('reference SHA256',hashlib.sha256(ref).hexdigest(),'shared',hashlib.sha256(shared).hexdigest())
