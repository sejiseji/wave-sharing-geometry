#!/usr/bin/env python3
"""Offline artificial fixed-LTI audio correction. Synthetic tones/noise only.
Not device measurements, hearing advice or an audible-quality test."""
import cmath, csv, json, math, random
from pathlib import Path
from functools import lru_cache
D=Path(__file__).resolve().parent/'results';D.mkdir(exist_ok=True)
FS=48000;N=4096;FLO=250;FHI=8000;DELAY=8;KNOTCH=128
FNOTCH=FS*KNOTCH/N
BOOST_DB=10.;GMAX=10**(BOOST_DB/20)
REG=.01;HEAD=.8;AMP_LIMIT=1.
@lru_cache(None)
def twids(n,inv):return [cmath.exp((1 if inv else -1)*1j*2*math.pi*k/n)for k in range(n//2)]
def recur(x,inv=False):
    if len(x)==1:return list(x)
    a=recur(x[::2],inv);b=recur(x[1::2],inv)
    t=[u*v for u,v in zip(twids(len(x),inv),b)]
    return [u+v for u,v in zip(a,t)]+[u-v for u,v in zip(a,t)]
def fft(x,inv=False):
    z=recur(x,inv)
    return [a/len(x)for a in z]if inv else z
def real_ifft(x):
    a=fft(x,True)
    assert max(abs(v.imag)for v in a)<1e-10
    return [v.real for v in a]
def freqs():return [(k if k<=N//2 else k-N)*FS/N for k in range(N)]
FREQ=freqs();BAND=[FLO<=abs(f)<=FHI for f in FREQ]
def plant(rz=.9995):
    # Artificial causal one-pole high/low-pass and biquad notch, plus 8-sample delay.
    # This is not a measured speaker or headphone response.
    a=math.exp(-2*math.pi*250/FS)
    b=math.exp(-2*math.pi*3500/FS)
    rp=.96;ct=math.cos(2*math.pi*FNOTCH/FS)
    c=(1-2*rp*ct+rp*rp)/(1-2*rz*ct+rz*rz)
    out=[]
    for f in FREQ:
        z=cmath.exp(-1j*2*math.pi*f/FS)
        hp=(1+a)*.5*(1-z)/(1-a*z)
        lp=(1-b)/(1-b*z)
        no=c*(1-2*rz*ct*z+rz*rz*z*z)/(1-2*rp*ct*z+rp*rp*z*z)
        out.append(hp*lp*no*z**DELAY)
    if rz==1.:
        # These two DFT bins are mathematically exactly zero (the defined
        # notch frequency is on a bin); represent the ideal null explicitly.
        out[KNOTCH]=out[N-KNOTCH]=0j
    return out
TARGET=[cmath.exp(-1j*2*math.pi*f*DELAY/FS)if band else 0j for f,band in zip(FREQ,BAND)]
def filters(H):
    flat=[complex(b,0)for b in BAND]
    inv=[];reg=[]
    for h,t,b in zip(H,TARGET,BAND):
        if not b:inv.append(0j);reg.append(0j);continue
        # A true null has no exact inverse; only finite-notch case invokes it.
        if h==0:inv.append(None)
        else:inv.append(t/h)
        g=t*h.conjugate()/(abs(h)**2+REG)
        if abs(g)>GMAX:g*=GMAX/abs(g)
        reg.append(g)
    return flat,inv,reg
def norm(x):return math.sqrt(sum(a*a for a in x))
def peak(x):return max(abs(v)for v in x)
def relerr(y,t):return norm([a-b for a,b in zip(y,t)])/norm(t)
def aligned_error(y,t):
    # A diagnostic gain alignment; not restoring actual loudness at the device.
    y2=sum(a*a for a in y)
    a=sum(b*c for b,c in zip(y,t))/y2 if y2 else 0.
    return relerr([a*v for v in y],t),a
def clip(x,lim):return [max(-lim,min(lim,a))for a in x]
def db(x):return 20*math.log10(max(x,1e-300))
def tsv(name,head,rows):
    with (D/name).open('w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(head);w.writerows(rows)
def signals():
    # Integer-grid sinusoidal components including the near-null frequency.
    bins=[22,43,86,KNOTCH,256,427,640]
    tones=[sum(math.cos(2*math.pi*k*i/N+.4*j) for j,k in enumerate(bins))for i in range(N)]
    rng=random.Random(20261229);noise=[rng.uniform(-1,1)for _ in range(N)]
    for name,x in [('periodic-multitone',tones),('seeded-band-noise',noise)]:
        band=real_ifft([a if b else 0j for a,b in zip(fft(x),BAND)])
        desired_peak=.65
        yield name,[v*desired_peak/peak(band)for v in band]
def freq_metrics(H,G):
    allerr=[];clearerr=[];mag=[];clearmag=[];phase=[]
    for h,g,t,b in zip(H,G,TARGET,BAND):
        if not b:continue
        a=h*g/t
        allerr.append(abs(a-1)**2)
        mag.append(db(abs(a))**2)
        if abs(h)>=.1:
            clearerr.append(abs(a-1)**2);clearmag.append(db(abs(a))**2)
            phase.append(abs(cmath.phase(a)))
    return [math.sqrt(sum(allerr)/len(allerr)),math.sqrt(sum(clearerr)/len(clearerr)),
            math.sqrt(sum(mag)/len(mag)),math.sqrt(sum(clearmag)/len(clearmag)),
            max(phase),db(max(abs(v)for v in G)),db(abs(H[KNOTCH]*G[KNOTCH]))]
def main():
    H=plant();flat,inv,reg=filters(H);assert all(g is not None for g in inv)
    print('artificial notch at',FNOTCH,'Hz, plant magnitude dB',db(abs(H[KNOTCH])))
    ff=[]
    for label,g in [('uncorrected',flat),('unlimited-inverse',inv),('regularized+10dB-boost-cap',reg)]:
        vals=freq_metrics(H,g)
        ff.append([label,*vals])
        print(label,'passband complex RMS / excluding <-20dB bins RMS / mag dB RMS / clear mag dB RMS / max phase clear rad / max boost dB / notch transfer dB:',[round(x,6)for x in vals])
    tsv('frequency-metrics.tsv',['method','passband_complex_rmse','excluding_deep_complex_rmse','passband_magnitude_db_rmse','excluding_deep_magnitude_db_rmse','max_phase_rad_except_deep','max_equalizer_gain_db','notch_combined_db'],ff)
    # Frequency-response curve for diagnostics, positive frequencies only.
    tsv('frequency-response.tsv',['frequency_Hz','plant_magnitude_db','uncorrected_combined_db','unlimited_combined_db','regularized_combined_db','unlimited_gain_db','regularized_gain_db'],
        [[FREQ[k],db(abs(H[k])),db(abs(H[k]*flat[k])),db(abs(H[k]*inv[k])),db(abs(H[k]*reg[k])),db(abs(inv[k])),db(abs(reg[k]))]
         for k in range(N//2+1)if BAND[k]])
    rows=[]
    for name,x in signals():
        X=fft(x);t=real_ifft([a*b for a,b in zip(X,TARGET)])
        assert max(abs(a-b)for a,b in zip(t,x[-DELAY:]+x[:-DELAY]))<1e-12
        for label,G,head in [('uncorrected',flat,False),('unlimited-inverse',inv,False),('unlimited-inverse+headroom',inv,True),
                             ('regularized-no-preamp-adjust',reg,False),('regularized+headroom',reg,True)]:
            raw=real_ifft([a*g for a,g in zip(X,G)])
            pre=peak(raw);scale=min(1.,HEAD/pre)if head else 1.
            drive=[a*scale for a in raw]
            lin=real_ifft([a*b for a,b in zip(fft(drive),H)])
            numclip=sum(abs(a)>AMP_LIMIT for a in drive)
            clipped=clip(drive,AMP_LIMIT)
            amp_out=real_ifft([a*b for a,b in zip(fft(clipped),H)])
            # Additional arbitrary transducer nonlinearity, after the LTI plant.
            intrinsic=clip(amp_out,.25)
            intrinsic_clips=sum(abs(v)>.25 for v in amp_out)
            aligned,aligngain=aligned_error(amp_out,t)
            vals=[name,label,db(max(abs(v)for v in G)),pre,db(scale),peak(drive),numclip,peak(lin),
                  relerr(lin,t),relerr(amp_out,t),aligned,aligngain,peak(amp_out),intrinsic_clips,relerr(intrinsic,t)]
            rows.append(vals)
            print(name,label,'rawpeak',round(pre,4),'preamp dB',round(db(scale),3),'clip samples',numclip,'linear error',round(vals[8],6),'ampclip error',round(vals[9],6),'aligned error',round(aligned,6),'intrinsic clip error',round(vals[-1],6))
        u=next(r for r in rows if r[0]==name and r[1]=='unlimited-inverse')
        b=next(r for r in rows if r[0]==name and r[1]=='regularized+headroom')
        assert u[8]<1e-12 and u[6]>0
        assert b[5]<=HEAD+1e-12 and b[6]==0
        v=next(r for r in rows if r[0]==name and r[1]=='unlimited-inverse+headroom')
        assert v[5]<=HEAD+1e-12 and v[6]==0 and v[10]<1e-12
    tsv('time-metrics.tsv',['signal','method','max_eq_gain_db','raw_drive_peak','preamp_adjust_db','scaled_drive_peak','amp_clipped_samples','linear_output_peak','linear_target_relative_error','amp_clipped_target_relative_error','amp_output_gain_aligned_relative_error','alignment_gain','amp_output_peak','intrinsic_clipped_samples','intrinsic_clipped_target_relative_error'],rows)
    # Mathematically exact spectral null: no finite LTI inverse restores it.
    exact=plant(1.);_,iv,rg=filters(exact)
    assert iv[KNOTCH] is None and rg[KNOTCH]==0
    s=[math.cos(2*math.pi*KNOTCH*i/N)for i in range(N)]
    z=real_ifft([a*b for a,b in zip(fft(s),exact)])
    assert peak(z)<1e-12
    print('ideal exact 1500Hz notch, inverse undefined, output tone peak',peak(z))
    # Shared fixed impulse-response convolution identity (known LTI operation).
    ir=real_ifft(H);f=[0.]*N;f[0]=.25;f[137]=-.5;f[900]=.125
    y=real_ifft([a*b for a,b in zip(fft(f),H)])
    shared=[.25*ir[i]-.5*ir[(i-137)%N]+.125*ir[(i-900)%N]for i in range(N)]
    er=max(abs(a-b)for a,b in zip(y,shared))
    assert er<1e-14
    print('fixed IR reuse (circular model) versus FFT product max abs',er)
    print('PASS; no music, sound file, device measurement or listener experiment')
if __name__=='__main__':main()
