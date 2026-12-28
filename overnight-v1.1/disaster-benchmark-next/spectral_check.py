#!/usr/bin/env python3
"""BP05 Case A incident g4, no filter/amplitude fit. Not a hydrodynamic prediction."""
import pathlib,math,cmath
p=pathlib.Path(__file__).resolve().parent/'sources/bp05-gA.txt'
rows=[list(map(float,l.split())) for l in p.open() if l.strip()]
base=[r[1] for r in rows if r[0]<268.];b=sum(base)/len(base)
a=[r[1]-b for r in rows if 268.<=r[0]<275.]
N=1024;fs=20.;G=9.81;D=.218
power=[abs(sum(v*cmath.exp(-2j*math.pi*k*j/N) for j,v in enumerate(a)))**2 for k in range(1,N//2+1)]
print('g4_rows',len(rows),'incident_sample_count',len(a),'peak_m',max(a),'peak_to_depth',max(a)/D,'fft_length',N,'window','rectangular, zero padded, DC excluded')
print('threshold_kh,threshold_freq_Hz,non_dc_spectrum_square_fraction')
for kh in [.2,.3,.5,1.]:
 f=math.sqrt(G/D*kh*math.tanh(kh))/(2*math.pi);tot=sum(power);v=sum(v for k,v in enumerate(power,1) if k*fs/N<f)/tot;print(f'{kh},{f:.9f},{v:.9f}')
