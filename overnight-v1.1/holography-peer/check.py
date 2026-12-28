#!/usr/bin/env python3
"""Independent angular-spectrum, periodic PSF, archived-render and timing check.
Only standard library; original candidate is read only."""
import cmath,math,csv,hashlib
from pathlib import Path
from functools import lru_cache
D=Path(__file__).resolve().parent
SRC=D.parent/'holography-scalar'
OUT=D/'results';OUT.mkdir(exist_ok=True)
TAU=2*math.pi

def transfer(n,dx,z):
    def f(m):return (m if m<n//2 else m-n)/(n*dx)
    return [cmath.exp(1j*TAU*z*cmath.sqrt(complex(1-f(x)**2-f(y)**2,0)))
            for y in range(n)for x in range(n)]

def dft2(u,n,inverse=False):
    sign=1 if inverse else -1
    norm=1/n**2 if inverse else 1
    return [norm*sum(u[y*n+x]*cmath.exp(sign*1j*TAU*(k*x+l*y)/n)
                     for y in range(n)for x in range(n))
            for l in range(n)for k in range(n)]

def maxdiff(a,b):return max(abs(x-y)for x,y in zip(a,b))
def tsv(name,head,rows):
    with (OUT/name).open('w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(head);w.writerows(rows)
def tiny():
    # Exact trigonometric result on 2x2 for dx=z=1/sqrt(2).
    h0=cmath.exp(1j*math.sqrt(2)*math.pi)
    analytic=(h0+3)/4
    assert abs(analytic)>=.5
    exact=dft2([h0,-1,-1,1],2,True)[3]
    assert abs(exact-analytic)<1e-15
    # Floating evaluation of q at the exactly grazing frequency q=0 can
    # be slightly on either side; check numerical result with explicit tolerance.
    numeric=dft2(transfer(2,1/math.sqrt(2),1/math.sqrt(2)),2,True)[3]
    assert abs(numeric-analytic)<1e-7
    print(f'2x2 analytic h11={analytic}, |h11|={abs(analytic):.12g} >= 1/2; direct numerical transfer h11={numeric}; floating grazing diff={abs(numeric-analytic):.9g}')
    # Independently evaluate forward-spectrum multiplication, translated PSF sum,
    # and a positive Fourier mode; include evanescent and all-propagating grids.
    rows=[]
    for n in [4,8]:
        for dx in [.4,.75]:
            z=2.3;h=transfer(n,dx,z);k=dft2(h,n,True)
            assert max(abs(v)for v in h)<=1+1e-15
            src=[(0,1+.5j),(n+2,-.25+1.25j),(n+2,.5-.25j),(n*n-1,-.75j)]
            u=[0j]* (n*n)
            for s,g in src:u[s]+=g
            y=dft2([a*b for a,b in zip(dft2(u,n),h)],n,True)
            p=[]
            for r in range(n*n):
                p.append(sum(g*k[((r//n-s//n)%n)*n+(r%n-s%n)%n]for s,g in src))
            error=maxdiff(y,p);assert error<1e-13
            kx,ky=1,1
            v=[cmath.exp(1j*TAU*(kx*(i%n)+ky*(i//n))/n)for i in range(n*n)]
            zfield=dft2([a*b for a,b in zip(dft2(v,n),h)],n,True)
            eig=maxdiff(zfield,[a*h[ky*n+kx]for a in v]);assert eig<1e-13
            adj=dft2([a*b.conjugate()for a,b in zip(dft2(v,n),h)],n,True)
            aa=dft2([a*b for a,b in zip(dft2(adj,n),h)],n,True)
            # Separate diagnostic with high-frequency highest mode, evanescent
            # for dx=.4 but all propagating for dx=.75.
            vhi=[(-1)**((i%n)+(i//n))+0j for i in range(n*n)]
            bp=dft2([a*b.conjugate()for a,b in zip(dft2(vhi,n),h)],n,True)
            rt=dft2([a*b for a,b in zip(dft2(bp,n),h)],n,True)
            ert=maxdiff(rt,vhi)
            if dx==.4:assert ert>.9
            else:assert ert<1e-13
            rows.append([n,dx,error,eig,ert])
    eps=1e-6;x=cmath.exp(1j*(math.pi-eps));y=cmath.exp(1j*(-math.pi+eps))
    circular=abs(cmath.phase(x*y.conjugate()))
    assert abs(circular-2*eps)<1e-14 and abs(cmath.phase(x)-cmath.phase(y))>6.
    assert abs((1+0j)+(-1+0j))**2==0 and abs(1+0j)**2+abs(-1+0j)**2==2
    tsv('tiny-dft.tsv',['n','dx','PSF_vs_DFT_max','mode_eigenvalue_error','adjoint_roundtrip_highmode_error'],rows)
    print('small direct DFT sign, normalization, coherent convolution, branch-crossing phase, and evanescent-adjoint checks PASS',rows)

# Independent recursive radix-2 FFT for stored 128x128 output.
@lru_cache(None)
def twids(n,inv):
    return [cmath.exp((1 if inv else -1)*1j*TAU*k/n)for k in range(n//2)]
def fft(x,inv=False):
    n=len(x)
    if n==1:return list(x)
    a=fft(x[::2],inv);b=fft(x[1::2],inv)
    t=[u*v for u,v in zip(twids(n,inv),b)]
    return [u+v for u,v in zip(a,t)]+[u-v for u,v in zip(a,t)]
def fft2(x,n,inv=False):
    norm=1/n**2 if inv else 1
    out=[fft(x[i:i+n],inv)for i in range(0,n*n,n)]
    cols=[fft([row[j]for row in out],inv)for j in range(n)]
    return [norm*cols[j][i]for i in range(n)for j in range(n)]
def propagate(x,h,n,adj=False):
    return fft2([a*(b.conjugate()if adj else b)for a,b in zip(fft2(x,n),h)],n,True)
def load(name):
    lines=(SRC/'results'/name).read_text().splitlines()
    n=int(lines[0]);v=[complex(*map(float,l.split(',')))for l in lines[1:]]
    assert len(v)==n*n and all(math.isfinite(a.real)and math.isfinite(a.imag)for a in v)
    return n,v
def stored_render():
    n,u=load('hologram.csv');assert n==128
    target=[load(f'target-{i}.csv')[1]for i in range(2)]
    h=[transfer(n,.75,z)for z in [15.,55.]]
    assert all(abs(abs(v)-1)<1e-15 for hh in h for v in hh)
    b=[propagate(x,hh,n,True)for x,hh in zip(target,h)]
    up=[a+c for a,c in zip(*b)]
    err=maxdiff(u,up);assert err<1e-12
    print('archived hologram vs independent recursive FFT combined-adjoint max complex difference',err)
    unit=[cmath.exp(1j*cmath.phase(a))for a in u]
    out=[]
    for i,hh in enumerate(h):
        y=propagate(u,hh,n);ph=propagate(unit,hh,n)
        f=load(f'focus-{i}.csv')[1];p=load(f'phase-{i}.csv')[1]
        e1=maxdiff(y,f);e2=maxdiff(ph,p);assert e1<1e-12 and e2<1e-12
        own=maxdiff(propagate(b[i],hh,n),target[i]);assert own<1e-12
        I=[abs(a)**2 for a in f];J=[abs(a)**2 for a in p]
        alpha=sum(I)/sum(J)
        ratio=math.sqrt(sum((a-alpha*b)**2 for a,b in zip(I,J))/sum(a*a for a in I))
        # Cross-talk from other layer remains in combined field. Own-layer
        # roundtrip isn't a claim of exact reconstruction of the combined field.
        T=[abs(a)**2 for a in target[i]]
        mix=math.sqrt(sum((a-b)**2 for a,b in zip(I,T))/sum(a*a for a in T))
        out.append([i,e1,e2,own,alpha,ratio,mix])
        print(f'layer{i} focus/phase FFT max {e1:.4g}/{e2:.4g}, own roundtrip {own:.4g}, normalized naive phase-only vs full-complex intensity L2 {ratio:.6f}, mixed full-complex vs target intensity L2 {mix:.6f}')
    tsv('stored-render.tsv',['layer','focus_complex_max','phase_complex_max','own_roundtrip_max','phase_intensity_scale','phase_vs_full_intensity_relL2','mixed_full_vs_target_intensity_relL2'],out)
def timing():
    out=[]
    for run in [1,2]:
        lines=(SRC/f'results/run{run}.csv').read_text().splitlines()
        h=next(i for i,s in enumerate(lines)if s.startswith('n,sources,'))
        data=list(csv.DictReader([s for s in lines[h:]if not s.startswith('#')]))
        assert len(data)==6
        for a in data:
            n=int(a['n']);s=int(a['sources']);r=int(a['receivers']);q=int(a['queries'])
            fp=float(a['fft_prep_us']);fq=float(a['fft_query_us']);ft=float(a['fft_total_us'])
            pp=float(a['psf_prep_us']);pq=float(a['psf_query_us']);pt=float(a['psf_total_us'])
            assert int(a['fft_logical_B'])==3*n*n*16+n*16 and int(a['psf_logical_B'])==3*n*n*16
            # medians independent, not required to sum exactly.
            out.append([run,n,s,r,q,fp,fq,ft,pp,pq,pt,ft/pt,int(a['fft_logical_B']),int(a['psf_logical_B'])])
    tsv('timing-check.tsv',['run','n','sources','receivers','queries','FFT_prep_us','FFT_query_total_us','FFT_total_us','PSF_prep_us','PSF_query_total_us','PSF_total_us','FFT_over_PSF_including_prep','FFT_logical_B','PSF_logical_B'],out)
    print('both logged runs, FFT/PSF prep-inclusive ratios:',[(a[0],a[1:5],round(a[11],4))for a in out])
if __name__=='__main__':tiny();stored_render();timing()
