#!/usr/bin/env python3
"""Independent BP5 aggregate QA, no WSG/Rust imports or raw data copies.
Read original measurements only in the separate local source repository.
Emit aggregate metrics, not source observations or traces.
"""
import csv,hashlib,json,zipfile,bisect,math,statistics,re
from pathlib import Path
P=Path(__file__).resolve().parent.parent/'disaster-benchmark-next'
S=P/'sources';R=P/'bp05-offshore'/'results'
G,D,L,X4,T0,TE=9.81,0.218,23.23,12.64,268.,277.
LOC=(12.64,15.04,17.22); WIN=((269.,275.),(270.,276.),(272.,277.))

def nums(line):
    try: a=tuple(map(float,line.split()));return a if len(a)==8 else None
    except ValueError:return None

def blob_sha1(p):
    v=p.read_bytes();return hashlib.sha1(f'blob {len(v)}\0'.encode()+v).hexdigest()

def depth(x):
    # independent piecewise bed elevation definition from Figure 1
    if x<=15.04:return D
    z=D-(min(x,19.40)-15.04)/53
    if x<=19.4:return z
    z-=(min(x,22.33)-19.40)/150
    if x<=22.33:return z
    return z-(x-22.33)/13

def metric(obs,pred,ts):
    e=math.fsum((a-b)**2 for a,b in zip(obs,pred));s=math.fsum(x*x for x in obs)
    oi=max(range(len(obs)),key=obs.__getitem__);pi=max(range(len(pred)),key=pred.__getitem__)
    return {'samples':len(obs),'rmse_m':math.sqrt(e/len(obs)),'relative_l2':math.sqrt(e/s),'obs_peak_m':obs[oi],'pred_peak_m':pred[pi],'obs_peak_time_s':ts[oi],'relative_peak_error':(pred[pi]-obs[oi])/obs[oi],'peak_time_error_s':ts[pi]-ts[oi]}

def main():
    t=json.loads((S/'nthmp-tree.json').read_text());assert not t['truncated'];
    for name,fn in [('BP5_description.pdf','bp05.pdf'),('gA.txt','bp05-gA.txt'),('tsunami3_runup.zip','bp05-tsunami3_runup.zip')]:
        public=next(x['sha'] for x in t['tree'] if x['path'].startswith('BP05-') and x['path'].endswith('/'+name));assert public==blob_sha1(S/fn)
    data=[nums(line) for line in (S/'bp05-gA.txt').read_text().splitlines()];assert None not in data
    with zipfile.ZipFile(S/'bp05-tsunami3_runup.zip')as z:
        zipped=[x for l in z.read('ts3a.txt').decode('latin1').splitlines() if(x:=nums(l)) is not None]
        assert zipped==data
        readme=z.read('tsunami3_readme.txt').decode('latin1');run=z.read('run3abc.txt').decode('latin1')
        assert re.search(r'4A\s+12\.64\s+0\.00\s+21\.8',readme) and re.search(r'5\s+15\.04\s+0\.00\s+21\.8',readme) and re.search(r'6\s+17\.22\s+0\.00\s+17\.7',readme)
        assert re.search(r'A\s+0\.05\s+0\.039\s+2\.74\s+0\.13',run)
    assert len(data)==600 and len(data[0])==8 and all(abs(b[0]-a[0]-.05)<1e-10 for a,b in zip(data,data[1:]));print('PASS official tree file SHA1, archive and gA numeric equality, Case A locations and amplitude ratios')
    ts=[a[0] for a in data];pre=[row for row in data if row[0]<T0];base=[statistics.fmean(row[j] for row in pre) for j in (1,2,3)];print('pre-wave sample count',len(pre),'input normalized max eta/d',max(row[1]-base[0] for row in data if T0<=row[0]<275)/D)
    def sample(t):
        if not T0<=t<275.:return 0.
        i=bisect.bisect_right(ts,t)-1;a=(t-ts[i])/(ts[i+1]-ts[i]);b=(data[i][1]-base[0]);c=(data[i+1][1]-base[0]) if ts[i+1]<275 else 0.
        return (1-a)*b+a*c
    c=math.sqrt(G*D);print('reference depth speed',c,'g4 to g5 travel',2.4/c,'approx wall-reflection earliest g6 time',T0+((L-X4)+(L-LOC[2]))/c,'left-wall-reflection earliest g4 time',T0+(2*X4-c*(275-T0))/c)
    summary={(int(a['vertices']),int(a['gage'])):a for a in csv.DictReader(open(R/'summary.csv'))}
    preds={};max_repro=0.;max_summary=0
    for n in (232,465,929):
        dx=L/n;dt=.30*dx/c;h=math.ceil((TE-T0)/dt)+1;x=[(i+.5)*dx for i in range(n)];d=[depth(v) for v in x];w=[(2*a*b/(a+b))*G*(dt/dx)**2 for a,b in zip(d,d[1:])];assert min(d)>0 and max(w)<=.09+1e-15
        # Prescribe u[0],u[1] independently, without generating two source events.
        old=[sample(T0-(p-X4)/c)for p in x];u=[sample(T0+dt-(p-X4)/c)for p in x]
        pairs=[]
        for loc in LOC:
            k=bisect.bisect_right(x,loc)-1;alpha=(loc-x[k])/dx;assert 0<=alpha<=1;pairs.append((k,alpha))
        def read(u):return tuple((1-a)*u[k]+a*u[k+1]for k,a in pairs)
        hist=[read(old),read(u)]
        for _ in range(2,h):
            flux=[0.]*n
            for k,weight in enumerate(w):
                f=weight*(u[k+1]-u[k]);flux[k]+=f;flux[k+1]-=f
            nxt=[2*v-o+f for v,o,f in zip(u,old,flux)];hist.append(read(nxt));old,u=u,nxt
        def at(t,j):
            z=(t-T0)/dt;k=math.floor(z);a=z-k
            return (1-a)*hist[k][j]+a*hist[min(k+1,h-1)][j]
        stored={(int(row['gage']),float(row['time_s'])):row for row in csv.DictReader(open(R/f'traces-{n}.csv'))}
        for j in range(3):
            ts_win=[];obs=[];pred=[]
            for row in data:
                t=row[0]
                if T0<=t<=TE:
                    y=row[j+1]-base[j];v=at(t,j);saved=stored[(j+4,t)];yes=WIN[j][0]<=t<=WIN[j][1]
                    assert (saved['window']=='true')==yes
                    assert abs(float(saved['observed_m'])-y)<=5.1e-10
                    err=abs(float(saved['predicted_m'])-v);max_repro=max(max_repro,err)
                    assert err<5.1e-10,(n,j,t,err)
                    if yes:ts_win.append(t);obs.append(y);pred.append(v)
            m=metric(obs,pred,ts_win);saved=summary[(n,j+4)]
            for k,v in m.items():
                delta=abs(float(saved[k])-v);max_summary=max(max_summary,delta)
                assert delta<6e-8 if k in ('relative_l2','relative_peak_error') else delta<1e-9,(n,j,k,delta)
            preds[(n,j)]=(obs,pred,ts_win)
            print('PASS independent stencil n',n,'gage',j+4,'n_samples',m['samples'],'RMSE_mm',m['rmse_m']*1000,'relL2%',m['relative_l2']*100,'peak_error%',m['relative_peak_error']*100,'peak_time_error',m['peak_time_error_s'])
    print('PASS independent solver vs stored nine-place CSV max absolute prediction difference',max_repro,'summary all numeric metric delta max',max_summary)
    for j in range(3):
        ref=preds[(929,j)][0];den=math.sqrt(math.fsum(x*x for x in ref));
        diffs=[]
        for a,b in [(232,465),(465,929)]:
            p=preds[(a,j)][1];q=preds[(b,j)][1];diffs.append(math.sqrt(math.fsum((x-y)**2 for x,y in zip(p,q)))/den*100)
        print('grid-grid relative-to-observation norm (%) gage',j+4,'232->465',diffs[0],'465->929',diffs[1])
    obs,pred,ts_win=preds[(929,1)];v=[sample(t-(LOC[1]-X4)/c)for t in ts_win];m=metric(obs,v,ts_win);print('uniform-delay baseline g5 RMSE_mm',m['rmse_m']*1000,'relL2%',m['relative_l2']*100)
    # Quantify original input discontinuity; independent of held-out waveform.
    print('cutoff sample near 275 magnitude mm',sample(274.95)*1000, 'T0 sample magnitude mm',sample(268.)*1000)
    # Independent real DFT sine/cosine sums, finite window, DC excluded.
    wave=[row[1]-base[0] for row in data if T0<=row[0]<275.];N=1024
    power=[math.fsum(v*math.cos(2*math.pi*k*j/N) for j,v in enumerate(wave))**2+math.fsum(v*math.sin(2*math.pi*k*j/N) for j,v in enumerate(wave))**2 for k in range(1,N//2+1)]
    for kh,expected in [(.2,.664305652),(.3,.870856838),(.5,.981664440),(1.,.998671896)]:
        f=math.sqrt(G/D*kh*math.tanh(kh))/(2*math.pi);r=math.fsum(v for k,v in enumerate(power,1) if k*20/N<f)/math.fsum(power);assert abs(r-expected)<6e-10
        print("PASS finite input spectrum square fraction kh<",kh,r)
    # Raw-value count and errors from run log are separate algebraic evidence.
    log=(R/'run.log').read_text();counts=re.findall(r'values=(\d+) direct_vs_stencil=([\de+.-]+) CQWS_vs_direct=([\de+.-]+)',log)
    assert len(counts)==3 and sum(int(x[0]) for x in counts)==18456 and all(float(x[1])==0 for x in counts)
    print('PASS separate Rust same-discrete-model compared values',sum(int(x[0]) for x in counts),'max CQWS vs direct',max(float(x[2])for x in counts))
if __name__=='__main__':main()
