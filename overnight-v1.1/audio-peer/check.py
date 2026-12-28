"""Independent numeric checks. Only prints aggregate metadata, no RIR samples."""
import csv, hashlib, math, pathlib, random, wave
base=pathlib.Path(__file__).resolve().parent.parent/'measured-acoustic-next'
rows=list(csv.DictReader(open(base/'fft-comparison/results/benchmark-real-reuse.tsv'),delimiter='\t'))
assert len(rows)==10
for ir in range(2):
    p=base/'data-local'/f'x06y0{ir+6}.wav'
    with wave.open(str(p),'rb') as w:
        assert (w.getnchannels(), w.getsampwidth(), w.getframerate(),w.getnframes())==(1,3,96000,192000)
        b=w.readframes(w.getnframes())
    k=[int.from_bytes(b[i:i+3],'little',signed=True) for i in range(0,len(b),3)]
    print('IR',ir,'sha256',hashlib.sha256(p.read_bytes()).hexdigest(),'sample_count',len(k),'peak',max(map(abs,k)),'rms',round(math.sqrt(sum(x*x for x in k)/len(k)),4))
    for row in [r for r in rows if int(r['ir'])==ir]:
        m,n=map(int,(row['m'],row['events']))
        e=[(0 if j==1 else j*3079,(-2,3,1,-1)[j%4],tuple((19*t+11)%17-8+(j if row['case']=='distinct_48' and t==0 else 0) for t in range(m))) for j in range(n)]
        f={}
        for d,g,h in e:
            for i,x in enumerate(h): f[d+i]=f.get(d+i,0)+g*x
        groups={}
        for d,g,h in e: groups.setdefault(h,[]).append((d,g))
        size=len(k)+max(f)+0
        N=1<<(size-1).bit_length()
        assert size==int(row['outlen']) and N==int(row['fft_len'])
        assert len(groups)==int(row['groups'])
        assert len(groups)*(len(k)+m-1)*8==int(row['shared_payload_bytes'])
        bound=max(map(abs,k))*sum(abs(g)*sum(map(abs,h)) for d,g,h in e)
        assert bound<2**53
        # Independent coefficient extraction in exact Python integer arithmetic,
        # with no full output written, using boundary and deterministic random indices.
        rs=random.Random(7)
        ts={0,1,size-1,size-2,len(k)-1,len(k)}|{d+x for d,g,h in e for x in (0,1,m-1,m)}|{rs.randrange(size) for _ in range(24)}
        ts={t for t in ts if 0<=t<size}
        for t in ts:
            direct=sum(g*k[t-i] for i,g in f.items() if 0<=t-i<len(k))
            shared=0
            for h,placements in groups.items():
                for d,g in placements:
                    shared+=g*sum(a*k[t-d-i] for i,a in enumerate(h) if 0<=t-d-i<len(k))
            assert direct==shared
        err=float(row['fft_max_abs_error']); assert math.isfinite(err) and err<0.5
        assert int(row['rounded_mismatch'])==0
        rerr=float(row['rfft_max_abs_error']); assert math.isfinite(rerr) and rerr<0.5
        assert int(row['rfft_rounded_mismatch'])==0
        print(ir,row['case'],'sampled_exact',len(ts),'integer_bound',bound,'shared_bytes',row['shared_payload_bytes'],'complex_spectrum_bytes',16*N,'real_spectrum_bytes',8*N,'real_scratch_bytes',8*N,'cold_complex_fft_over_share',round(float(row['fft_cold_ms'])/float(row['share_cold_ms']),3),'cold_real_fft_over_share',round(float(row['rfft_cold_ms'])/float(row['share_cold_ms']),3),'real_fft_error',rerr)
# Distinct integers can collapse on conversion to f64 outside contract.
assert float(2**53+1)==float(2**53)
# The exact linear sequence result need not equal nonlinear clipping.
assert min(3,2+2)!=min(3,2)+min(3,2)
print('PASS independent aggregate checks and two contract counterexamples')
