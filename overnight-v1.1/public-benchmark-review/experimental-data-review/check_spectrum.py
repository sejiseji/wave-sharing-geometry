#!/usr/bin/env python3
"""Diagnostics from the published 7mm flat-bed wave-probe CSV, not a WSG fit.
No physical forecasts, no model parameters inferred from individual measurements.
Standard-library-only FFT, all four probe channels.
"""
import csv,math,cmath,hashlib,datetime,pathlib,json
ROOT=pathlib.Path(__file__).resolve().parent
RATE=125.;G=9.81;DEPTH=.6
P=ROOT/'sources/lande-test370060.csv'
def fft(xs):
    a=list(map(complex,xs));n=len(a);j=0
    for i in range(1,n):
        b=n>>1
        while b and j&b:j^=b;b>>=1
        j^=b
        if i<j:a[i],a[j]=a[j],a[i]
    m=2
    while m<=n:
        z=cmath.exp(-2j*math.pi/m)
        for i in range(0,n,m):
            w=1+0j
            for k in range(i,i+m//2):
                u=a[k];v=w*a[k+m//2];a[k]=u+v;a[k+m//2]=u-v;w*=z
        m*=2
    return a

def kh(f,h):
    target=(2*math.pi*f)**2*h/G;lo,hi=0.,max(1.,target+1)
    for _ in range(64):
        mid=(lo+hi)/2
        if mid*math.tanh(mid)<target:lo=mid
        else:hi=mid
    return (lo+hi)/2

def main():
    assert hashlib.md5(P.read_bytes()).hexdigest()=='c16ebbe6adbfc794b49f5769038c075f'
    rows=list(csv.reader(P.open()));assert all(len(row)==6 for row in rows)
    ts=[datetime.datetime.strptime(r[0],'%m/%d/%Y %H:%M:%S.%f') for r in rows]
    assert all((b-a).total_seconds()==.008 for a,b in zip(ts,ts[1:])), 'sample timing mismatch'
    print('probe,rows,fft_length,peak_Hz,peak_kh,phase_speed_ratio_shallow_over_exact,energy_frac_kh_lt_0_3,energy_frac_0_9_to_1_9_Hz')
    for j in range(1,5):
        x=[float(r[j]) for r in rows];assert all(math.isfinite(v) for v in x);n=len(x);m=sum(x)/n;z=[(v-m)*(0.5-0.5*math.cos(2*math.pi*i/(n-1))) for i,v in enumerate(x)];N=1<<(n-1).bit_length();z+= [0.]*(N-n)
        Y=fft(z);e=[abs(y)**2 for y in Y[:N//2+1]];e[0]=0;freq=[i*RATE/N for i in range(len(e))];p=max(range(1,len(e)),key=e.__getitem__);f=freq[p];khp=kh(f,DEPTH);shallow_max_f=math.sqrt(G/DEPTH*.3*math.tanh(.3))/(2*math.pi);total=sum(e)
        low=sum(v for f0,v in zip(freq,e) if f0<shallow_max_f)/total;band=sum(v for f0,v in zip(freq,e) if .9<=f0<=1.9)/total
        print(f'{j},{n},{N},{f:.8f},{khp:.8f},{math.sqrt(khp/math.tanh(khp)):.8f},{low:.8f},{band:.8f}')
if __name__=='__main__':main()
