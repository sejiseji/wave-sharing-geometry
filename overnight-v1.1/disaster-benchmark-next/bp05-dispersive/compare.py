#!/usr/bin/env python3
"""Historical NTHMP BP05 A first incident pulse g4→g5; uniform wet .218 m only.
Comparing nondispersive delay with linear finite-depth gravity-wave phase transfer.
No fit, no slope model, no run-up/disaster forecast, no data redistribution.
"""
import csv,math,cmath,statistics,pathlib,hashlib
ROOT=pathlib.Path(__file__).resolve().parent
RAW=ROOT.parent/'sources/bp05-gA.txt'
DT=.05;FS=20.;G=9.81;D=.218;L=2.4;C=math.sqrt(G*D)
INPUT=(268.,275.);EVAL=(270.,276.);START=250.;TAU=L/C

def fft(xs,inverse=False):
 a=list(map(complex,xs));n=len(a);j=0;assert n&(n-1)==0
 for i in range(1,n):
  bit=n>>1
  while j&bit:j^=bit;bit>>=1
  j^=bit
  if i<j:a[i],a[j]=a[j],a[i]
 m=2
 while m<=n:
  z=cmath.exp((2j if inverse else -2j)*math.pi/m)
  for i in range(0,n,m):
   w=1+0j
   for k in range(i,i+m//2):
    u=a[k];v=w*a[k+m//2];a[k]=u+v;a[k+m//2]=u-v;w*=z
  m*=2
 if inverse:a=[x/n for x in a]
 return a

def wavenumber(f):
 # positive-frequency root; x=kh; monotone x*tanh(x).
 target=(2*math.pi*f)**2*D/G
 lo=0.;hi=max(1.,target+1.)
 for _ in range(70):
  mid=(lo+hi)/2
  if mid*math.tanh(mid)<target:lo=mid
  else:hi=mid
 x=(lo+hi)/2
 return x/D

def phase_propagation(x,disp):
 n=len(x);a=fft(x);out=[0j]*n;out[0]=complex(a[0].real,0.) # retain mean, k=0
 for j in range(1,n//2):
  f=j*FS/n;k=wavenumber(f) if disp else 2*math.pi*f/C
  z=a[j]*cmath.exp(-1j*k*L);out[j]=z;out[-j]=z.conjugate()
 # Nyquist self-conjugate bin has no independent sine at sampled times.
 # Use the real projection, don't silently leave a complex-valued signal.
 j=n//2;f=FS/2;k=wavenumber(f) if disp else 2*math.pi*f/C;out[j]=complex(a[j].real*math.cos(k*L),0.)
 energy=sum(abs(q)**2 for q in a);nyq=abs(a[j])**2/energy
 y=fft(out,True);assert max(abs(z.imag) for z in y)<1e-10
 return [z.real for z in y],nyq

def stats(obs,pred,t):
 ds=[p-o for o,p in zip(obs,pred)];n=len(obs);a=max(obs);b=max(pred);return ((sum(d*d for d in ds)/n)**.5,(sum(d*d for d in ds)/sum(o*o for o in obs))**.5,a,b,(b-a)/a,t[obs.index(a)],t[pred.index(b)],t[pred.index(b)]-t[obs.index(a)])

def main():
 rows=[list(map(float,l.split())) for l in RAW.open() if l.strip()];assert len(rows)==600 and all(len(r)==8 for r in rows);assert all(abs(b[0]-a[0]-DT)<1e-9 for a,b in zip(rows,rows[1:]))
 b4=statistics.mean(x[1] for x in rows if x[0]<INPUT[0]);b5=statistics.mean(x[2] for x in rows if x[0]<INPUT[0]);rows_eval=[r for r in rows if EVAL[0]<=r[0]<=EVAL[1]];times=[r[0] for r in rows_eval];obs=[r[2]-b5 for r in rows_eval]
 samples={round((r[0]-START)*FS):r[1]-b4 for r in rows if INPUT[0]<=r[0]<INPUT[1]};assert len(samples)==140
 def interp(t):
  k=(t-START)*FS;i=math.floor(k);f=k-i
  return (1-f)*samples.get(i,0.)+f*samples.get(i+1,0.)
 base=[interp(t-TAU) for t in times];records=[('nondispersive-linear-interp',0,*stats(obs,base,times))];traces={};ny=[]
 for n in [1024,2048,4096]:
  data=[0.]*n
  for i,x in samples.items():data[i]=x
  for name,disp in [('nondispersive-fft',False),('dispersive-fft',True)]:
   full,nyq=phase_propagation(data,disp);pr=[full[round((t-START)*FS)] for t in times];records.append((name,n,*stats(obs,pr,times)));traces[(name,n)]=pr;ny.append((name,n,nyq,max(abs(x) for x in full[:round((INPUT[0]-START)*FS)])))
 with (ROOT/'results/summary.csv').open('w',newline='') as f:
  w=csv.writer(f);w.writerow(['method','fft_length','rmse_m','relative_l2','obs_peak_m','pred_peak_m','relative_peak_error','obs_peak_time_s','pred_peak_time_s','peak_time_error_s']);w.writerows(records)
 with (ROOT/'results/traces-local-only.csv').open('w',newline='') as f:
  w=csv.writer(f);keys=list(traces);w.writerow(['time_s','g5_measured_m','nondispersive_interp_m',*[f'{k[0]}_{k[1]}' for k in keys]]);w.writerows(zip(times,obs,base,*[traces[k] for k in keys]));
 with (ROOT/'results/diagnostics.txt').open('w') as f:
  print('g4 source blob SHA256:',hashlib.sha256(RAW.read_bytes()).hexdigest(),file=f);print('window',INPUT,'eval',EVAL,'sampling',DT,'flat d',D,'distance',L,'gravity',G,'nondispersive_tau',TAU,'baseline g4/g5',b4,b5,'input first/last',samples[min(samples)],samples[max(samples)],'input count',len(samples),'held-out count',len(obs),file=f)
  print('method,N,Nyquist bin fraction (two-sided),max_abs_reconstructed_pre_input_m',file=f)
  for l in ny:print(*l,sep=',',file=f)
  for name in ['dispersive-fft','nondispersive-fft']:
   for n in [1024,2048]:
    d=[x-y for x,y in zip(traces[(name,n)],traces[(name,4096)])];print('padding difference vs4096',name,n,'max',max(map(abs,d)),'rms',math.sqrt(sum(x*x for x in d)/len(d)),file=f)
  print('f Hz,kh,phase_delay_s,group_delay_s',file=f)
  for f0 in [.1,.3,.5,1.,2.,10.]:
   k=wavenumber(f0);x=k*D;w=2*math.pi*f0;cp=w/k;cg=.5*cp*(1+2*x/math.sinh(2*x));print(f0,x,L/cp,L/cg,sep=',',file=f)
 print((ROOT/'results/summary.csv').read_text());print((ROOT/'results/diagnostics.txt').read_text())
if __name__=='__main__':main()
