"""Independent exact arithmetic, timing metadata only. No real speech or audio."""
from pathlib import Path
import csv, hashlib, math
from fractions import Fraction as F
base=Path(__file__).resolve().parent.parent/'tts-acceleration-profile'
# A small 2-channel case with overlapping first-stage impulses (p>stride).
X=[[1,-2,0,3],[-1,2,1,-3]]
P=[[2,1,-1,3,1],[-2,0,1,1,-1]]
K=[[1,-3,2],[-1,2,2]]
U=3;T=(len(X[0])-1)*U+len(P[0])+len(K[0])-1
def conv(a,b):
    return [sum(a[i]*b[t-i] for i in range(max(0,t-len(b)+1),min(t+1,len(a)))) for t in range(len(a)+len(b)-1)]
def at(a,t):return a[t] if 0<=t<len(a) else 0
# Explicit zero-stuffed input oracle, independent from scatter.
D=[[at(x,i//U) if i%U==0 else 0 for i in range((len(x)-1)*U+1)] for x in X]
ref=[sum(v) for v in zip(*(conv(conv(x,p),k) for x,p,k in zip(D,P,K)))]
assert len(ref)==T
kernels=[conv(p,k) for p,k in zip(P,K)]
fused=[sum(a*at(k,t-i*U) for x,k in zip(X,kernels) for i,a in enumerate(x)) for t in range(T)]
assert ref==fused
# Exact blocked coefficient extraction. No prospective events are read.
for block in [1,2,3,4,7]:
    z=[]
    for start in range(0,len(X[0]),block):
        end=min(start+block,len(X[0]))
        horizon=min(end*U,T)
        z.extend(sum(a*at(k,t-i*U) for x,k in zip(X,kernels) for i,a in enumerate(x[:end])) for t in range(start*U,horizon))
    z.extend(sum(a*at(k,t-i*U) for x,k in zip(X,kernels) for i,a in enumerate(x)) for t in range(len(z),T))
    assert ref==z
# Nonlinear stage and cropping break convolution associativity as implementation shortcut.
x=[1,-1];p=[1,1];h=[1,-1]
a=conv(x,p)
fused=conv(x,conv(p,h))
assert conv(a,h)==fused
assert conv([max(F(-1,2),min(F(1,2),q)) for q in a],h)!=fused
assert conv(a[1:],h)!=fused[1:]
print('PASS independent exact 2-channel overlapping stride, 5 blocks, nonlinear and crop counterexamples')
for fn in ['bench1.csv','bench2.csv']:
    rows=list(csv.DictReader(open(base/'results'/fn)))
    assert len(rows)==7
    old=list(csv.DictReader(open(base/'results/before-stream-timing'/fn)))
    assert len(old)==7
    stable=[k for k in rows[0] if not k.endswith('_us')]
    for a,b in zip(rows,old):
        assert all(a[k]==b[k] for k in stable)
    for r in rows:
        frames,ch,up,p,h=map(int,[r['frames'],r['channels'],r['up'],r['p'],r['h']])
        length=p+h-1;out=(frames-1)*up+length
        assert out==int(r['out_samples'])
        kind=2 if 'burst' in r['case'] else 1 if 'sparse' in r['case'] else 0
        def active(i,j):
            envelope=(64<=i<128) if kind==2 else (i%8==0) if kind==1 else True
            return envelope and ((i*37+j*13)%17)!=8
        count=sum(active(i,j) for i in range(frames) for j in range(ch))
        peak=max(sum(active(i,j) for j in range(ch) for i in range(t,min(t+64,frames))) for t in range(0,frames,64))
        assert count==int(r['active_first']) and peak==int(r['stream_64_max_active']) and peak*length==int(r['stream_64_max_terms'])
        B=min(frames,64)*up;stream=(B+2*(length-1))*8
        assert stream==int(r['stream_64_work_plus_tail_B'])
        stage=stream if p==1 else max(3*B+(ch+1)*(p+h-2),(ch+2)*(p+h-2))*8
        assert stage==int(r['stage_stream_64_work_plus_tails_B'])
        assert ch*(p+h)*8==int(r['original_kernels_B']) and ch*length*8==int(r['composite_kernels_B'])
        b=min(max(256,(1<<(length-1).bit_length())//2),(frames-1)*up+1)
        n=1<<(b+length-2).bit_length()
        assert int(r['ola_block'])==b and int(r['ola_fft_len'])==n
        assert int(r['ola_plan_plus_spectra_B'])==(ch+1)*n*16
        assert all(math.isfinite(float(r[k])) for k in ['max_direct_shared_error','max_direct_ola_error','stream_error','stage_stream_error'])
        assert float(r['max_direct_shared_error'])==float(r['stream_error'])==float(r['stage_stream_error'])==0
        for prefix in ['stream','stage_stream']:
            total=float(r[prefix+'_total_observed_us']);parts=[float(r[prefix+k]) for k in ['_64_max_observed_us','_setup_max_observed_us','_flush_max_observed_us']]
            assert all(math.isfinite(x) and 0<=x<=total for x in parts)
        print(fn,r['case'],'outlen',out,'active',count,'peak',peak,'terms',peak*length,'direct/shared_incl_prep',round(float(r['direct_total_us'])/float(r['shared_total_us']),3),'shared/ola_incl_prep',round(float(r['shared_total_us'])/float(r['ola_total_us']),3))
print('source_sha256',hashlib.sha256((base/'src/main.rs').read_bytes()).hexdigest())
print('PASS 14 aggregate rows and independent exact oracle')
