#!/usr/bin/env python3
"""Independent raw outputs, timing logs, and exact local support check.
Read only the candidate tree; all generated evidence stays in this directory."""
from fractions import Fraction as F
from pathlib import Path
from statistics import median
import csv,hashlib,struct,json
HERE=Path(__file__).resolve().parent
SRC=HERE.parent/'shader-wave'
OUT=HERE/'results';OUT.mkdir(exist_ok=True)
def tsv(name,headers,rows):
    with (OUT/name).open('w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(headers);w.writerows(rows)
def hash_(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def logs():
    headers=['run','case','rendered_frames','direct_gpu_ms','direct_wall_ms','shared_gpu_ms','shared_wall_ms','compact_gpu_ms','compact_wall_ms','fused_gpu_ms','fused_wall_ms','prep_gpu_ms','prep_wall_ms','pack_gpu_ms','pack_wall_ms','shared_prep_gpu_ms','shared_prep_wall_ms','compact_prep_gpu_ms','compact_prep_wall_ms','fused_prep_gpu_ms','fused_prep_wall_ms','wall_speedup_shared_incl','wall_speedup_compact_incl','wall_speedup_fused_incl']
    results=[]
    for run in [1,2]:
        lines=(SRC/f'results/run{run}.log').read_text().splitlines()
        start=next(i for i,x in enumerate(lines) if x.startswith('case,rep,'))
        rows=list(csv.DictReader(lines[start:]))
        assert len(rows)==20
        k=rows[0]
        assert int(k['full_cache_B'])==6291456
        assert int(k['compact_cache_with_meta_B'])==3627736
        for case in ['seq1','seq8','seq32','seek4','seek32']:
            rr=[r for r in rows if r['case']==case]
            assert len(rr)==4 and {int(r['rep'])for r in rr}=={0,1,2,3}
            def m(key):return median(float(r[key])for r in rr)
            for r in rr:
                for col in ('gpu_ms','wall_ms'):
                    a=float(r['prep_'+col]);b=float(r['pack_'+col])
                    for mode,extra in [('shared',a),('compact',a+b),('fused',a+b)]:
                        assert abs(float(r[f'{mode}_including_prep_{col}'])-(extra+float(r[f'{mode}_{col}'])))<1e-9
                assert int(r['rendered_frames'])==(288 if case.startswith('seq')else 8)
            row=[run,case,int(rr[0]['rendered_frames'])]
            for mode in ['direct','shared','compact','fused','prep','pack']:
                row+= [m(f'{mode}_gpu_ms'),m(f'{mode}_wall_ms')]
            for mode in ['shared','compact','fused']:
                row += [m(f'{mode}_including_prep_gpu_ms'),m(f'{mode}_including_prep_wall_ms')]
            row += [m('direct_wall_ms')/m(f'{mode}_including_prep_wall_ms')for mode in ['shared','compact','fused']]
            results.append(row)
        print(f'run{run}: 20 timing lines and preparation sums verified')
    tsv('timing-medians.tsv',headers,results)
    print('median direct vs full/packed/fused (wall incl prep):')
    for r in results:print(r[0],r[1],*(round(x,3)for x in [r[4],r[16],r[18],r[20],r[21],r[22],r[23]]))
def raw():
    a=(SRC/'results/direct-96.rgba').read_bytes();b=(SRC/'results/shared-96.rgba').read_bytes()
    n=128;h=96;size=n*n*h
    assert len(a)==len(b)==size*4
    assert all(x==255 for x in a[3::4]) and all(x==255 for x in b[3::4])
    # Bytewise differences in existing GPU output, independent of Swift comparison.
    changed=0;mx=0;total=0;positions=[]
    for t in range(h):
        for i in range(n*n):
            j=(t*n*n+i)*4
            x=a[j:j+3];y=b[j:j+3]
            if x!=y:
                e=[abs(l-r)for l,r in zip(x,y)]
                changed+=1;mx=max(mx,*e);total+=sum(e)
                positions.append([t,i%n,i//n,*x,*y,*e])
    assert changed==6 and mx==9 and total==49
    print(f'raw direct vs shared: {changed}/{size} pixels, maxchannel {mx}, channel mean {total/(size*3):.17g}, alpha 255 everywhere')
    tsv('raw-different-pixels.tsv',['t','x','y','direct_R','direct_G','direct_B','shared_R','shared_G','shared_B','abs_dR','abs_dG','abs_dB'],positions)
    for run in [1,2]:
        rows=(SRC/f'results/visual-run{run}.sha256').read_text().splitlines()
        for row in rows:
            digest,path=row.split();assert hash_(SRC/path)==digest
    assert (SRC/'results/visual-run1.sha256').read_bytes()==(SRC/'results/visual-run2.sha256').read_bytes()
    print('source visual hashes from both logged GPU runs match presently stored raw/PNG')
    # Minimal ISO BMFF parser; no third-party tool and no decoding/re-encoding.
    f=(SRC/'results/ripple-direct-vs-shared.mp4').read_bytes()
    def boxes(start,end):
        p=start
        while p+8<=end:
            n,k=struct.unpack_from('>I4s',f,p);header=8
            if n==1:n=struct.unpack_from('>Q',f,p+8)[0];header=16
            if n==0:n=end-p
            assert n>=header and p+n<=end
            yield k,p+header,p+n
            p+=n
        assert p==end or p+8>end
    def get(start,end,k):
        c=[(a,b)for typ,a,b in boxes(start,end)if typ==k]
        assert len(c)==1,(k,c)
        return c[0]
    moov=get(0,len(f),b'moov')
    traks=[(a,b)for k,a,b in boxes(*moov)if k==b'trak'];assert len(traks)==1
    tkhd=get(*traks[0],b'tkhd');w,h=struct.unpack_from('>II',f,tkhd[1]-8)
    mdia=get(*traks[0],b'mdia');hdlr=get(*mdia,b'hdlr')
    assert f[hdlr[0]+8:hdlr[0]+12]==b'vide'
    mdhd=get(*mdia,b'mdhd');ver=f[mdhd[0]]
    ts,dur=struct.unpack_from('>II',f,mdhd[0]+12)if ver==0 else struct.unpack_from('>IQ',f,mdhd[0]+20)
    minf=get(*mdia,b'minf');stbl=get(*minf,b'stbl')
    stsd=get(*stbl,b'stsd');codec=f[stsd[0]+12:stsd[0]+16]
    stsz=get(*stbl,b'stsz');nsamp=struct.unpack_from('>I',f,stsz[0]+8)[0]
    stts=get(*stbl,b'stts');nr=struct.unpack_from('>I',f,stts[0]+4)[0]
    entries=[struct.unpack_from('>II',f,stts[0]+8+i*8)for i in range(nr)]
    assert codec==b'avc1' and (w/65536,h/65536)==(256,128)
    assert nsamp==sum(c for c,d in entries)==96
    assert dur==sum(c*d for c,d in entries)==4*ts
    assert all(d*24==ts for c,d in entries)
    print(f'MP4 independently parsed: one video-only track {codec.decode()}, {w/65536:g}x{h/65536:g}, samples={nsamp}, timescale={ts}, duration={dur/ts:g}s, fps={nsamp/(dur/ts):g}, stts={entries}')
    print('MP4 SHA256',hash_(SRC/'results/ripple-direct-vs-shared.mp4'))
def support():
    # Independent exact Fraction finite recurrence, small periodic ring-grid.
    # Brush is a 5x5 Cartesian product; max coordinate radius 2, not Manhattan 2.
    w=[F(1),F(5,8),F(1,8)];c2=F(1,8)
    def brush(x,y,n,e):
        ex,ey,_,gain=e
        dx=min((x-ex)%n,(ex-x)%n);dy=min((y-ey)%n,(ey-y)%n)
        return gain*w[dx]*w[dy] if max(dx,dy)<=2 else F(0)
    def evolve(n,h,es,wall=None):
        p=[F(0)]*(n*n);u=p.copy();frames=[]
        for t in range(h):
            v=[]
            for y in range(n):
                for x in range(n):
                    q=y*n+x
                    neighbors=[((x+1)%n,y),((x-1)%n,y),(x,(y+1)%n),(x,(y-1)%n)]
                    acc=sum(u[q] if wall is not None and {x,a}=={wall,wall+1} else u[b*n+a]for a,b in neighbors)-4*u[q]
                    f=sum(brush(x,y,n,e)for e in es if e[2]==t)
                    v.append(2*u[q]-p[q]+c2*acc+f)
            frames.append(v);p,u=u,v
        return frames
    total_omitted=0;total_exact=0;cases=[]
    for n in [6,8,10,12,14]:
        h=n+2;k=evolve(n,h,[(0,0,0,F(1))])
        pack=[]
        for age,field in enumerate(k):
            rad=age+2
            side=min(n,2*rad+1)
            if side==n:
                data=list(field)
            else:
                data=[field[((y-rad)%n)*n+(x-rad)%n]for y in range(side)for x in range(side)]
            for y in range(n):
                for x in range(n):
                    sx=x-n if x>=n/2 else x;sy=y-n if y>=n/2 else y
                    if side==n:q=data[y*n+x]
                    elif abs(sx)<=rad and abs(sy)<=rad:q=data[(sy+rad)*side+sx+rad]
                    else:q=F(0);total_omitted+=1
                    assert field[y*n+x]==q
            pack.append((rad,side,data))
        es=[(0,0,0,F(1,2)),(n-1,n-2,2,F(-3,8)),(n//2,1,3,F(5,16)),(1,n-1,h-1,F(-1,4))]
        direct=evolve(n,h,es)
        def val(t,x,y):
            ans=F(0)
            for ex,ey,d,g in es:
                if d>t:continue
                r,side,data=pack[t-d];xx=(x-ex)%n;yy=(y-ey)%n
                sx=xx-n if xx>=n/2 else xx;sy=yy-n if yy>=n/2 else yy
                if side==n:ans+=g*data[yy*n+xx]
                elif abs(sx)<=r and abs(sy)<=r:ans+=g*data[(sy+r)*side+sx+r]
            return ans
        for t in range(h):
            for y in range(n):
                for x in range(n):
                    v=val(t,x,y);assert v==direct[t][y*n+x]
                    # Fused shader's 5 summed samples must precede derivative
                    # and nonlinear shade; exact stencil equivalence.
                    sx=val(t,(x+1)%n,y)-val(t,(x-1)%n,y)
                    sy=val(t,x,(y+1)%n)-val(t,x,(y-1)%n)
                    assert sx==direct[t][y*n+(x+1)%n]-direct[t][y*n+(x-1)%n]
                    assert sy==direct[t][((y+1)%n)*n+x]-direct[t][((y-1)%n)*n+x]
                    total_exact+=1
        wall=evolve(n,h,es,n//2);diff=sum(a!=b for x,y in zip(direct,wall)for a,b in zip(x,y))
        assert diff>0
        cases.append([n,h,sum(min(n,2*(age+2)+1)**2 for age in range(h)),diff])
    tsv('exact-support.tsv',['grid_side','horizon','packed_entries','wall_changed_samples'],cases)
    n=128;h=96;full=n*n*h
    retained=sum(min(n,2*(age+2)+1)**2 for age in range(h))
    omitted=full-retained
    assert omitted==666314 and retained*4==3626200
    meta=h*16;assert retained*4+meta==3627736
    print(f'exact independent Fraction support/compose/fused slope checks: {total_exact} samples, {total_omitted} omitted zeros, 5 grids; wall negative all cases')
    print(f'actual atlas geometry: full={full*4} packed={retained*4} metadata={meta} pair total={full*4+retained*4+meta} omitted={omitted}, compact saving (atlas only, incl metadata)={(1-(retained*4+meta)/(full*4))*100:.5f}%')
if __name__=='__main__':
    logs();raw();support()
