#!/usr/bin/env python3
"""Independent numeric audit of fixed headphone-EQ experiment; no audio output."""
import ctypes as C, hashlib, csv, json, itertools, sys
from pathlib import Path
import numpy as np
P=Path(sys.argv[1] if len(sys.argv)>1 else "../fabian-superlux/sources/superlux.sofa")
BASE=Path(sys.argv[2] if len(sys.argv)>2 else "../fabian-superlux/summary.csv")
SHA="516c9c604815a78af86cecc41f2d5ef392c18510de498639de53e7ae036ffd0a"
assert hashlib.sha256(P.read_bytes()).hexdigest()==SHA
h=C.CDLL("libhdf5_serial.so.310");hl=C.CDLL("libhdf5_serial_hl.so.310")
hid=C.c_int64
h.H5Fopen.argtypes=[C.c_char_p,C.c_uint,hid];h.H5Fopen.restype=hid
h.H5Fclose.argtypes=[hid];h.H5Fclose.restype=C.c_int
hl.H5LTget_dataset_ndims.argtypes=[hid,C.c_char_p,C.POINTER(C.c_int)]
hl.H5LTget_dataset_ndims.restype=C.c_int
hl.H5LTget_dataset_info.argtypes=[hid,C.c_char_p,C.POINTER(C.c_uint64),C.POINTER(C.c_int),C.POINTER(C.c_size_t)]
hl.H5LTget_dataset_info.restype=C.c_int
hl.H5LTread_dataset_double.argtypes=[hid,C.c_char_p,C.POINTER(C.c_double)]
hl.H5LTread_dataset_double.restype=C.c_int
f=h.H5Fopen(str(P).encode(),0,0);assert f>=0
def load(key):
    n=C.c_int();assert hl.H5LTget_dataset_ndims(f,key,C.byref(n))>=0
    dims=(C.c_uint64*n.value)();kind=C.c_int();sz=C.c_size_t()
    assert hl.H5LTget_dataset_info(f,key,dims,C.byref(kind),C.byref(sz))>=0
    a=np.empty(tuple(dims),dtype=float)
    assert hl.H5LTread_dataset_double(f,key,a.ctypes.data_as(C.POINTER(C.c_double)))>=0
    return a
try:
    ir=load(b"Data.IR");fs=load(b"Data.SamplingRate");delay=load(b"Data.Delay")
finally:assert h.H5Fclose(f)>=0
assert ir.shape==(12,2,4096) and fs.size==1 and float(fs.item())==44100 and np.isfinite(ir).all()
assert delay.shape==(1,2) and np.all(delay==0)
# Independent full complex FFT and take nonnegative bins, versus rFFT.
M=np.abs(np.fft.fft(ir,axis=-1)[...,:2049])
freq=np.arange(2049)*44100/4096
mid=(freq>=500)&(freq<=2000)
bands=[(100,500),(500,2000),(2000,8000),(100,8000)]
# Equivalent octave boundaries precomputed; prefix sums give box means.
lo=np.searchsorted(freq,freq*2**(-1/6),side="left")
hi=np.searchsorted(freq,freq*2**(1/6),side="right")
assert np.all(hi>lo)
def smooth(v):
    cs=np.concatenate([np.zeros((v.shape[0],1)),np.cumsum(v,axis=1)],axis=1)
    r=(cs[:,hi]-cs[:,lo])/(hi-lo)
    r[:,0]=1.
    return r
def cap(A):return np.clip(A/(A*A+.01),10**(-12/20),10**(6/20))
def fit(M,train):
    # All statistics are derived solely from indexed training data.
    reference=np.exp(np.log(M[train][...,mid]).mean())
    A=M[train]/reference
    mu=A.mean(axis=0)
    s=smooth(mu)
    d={"uncorrected":np.ones_like(mu),
       "single-reseat-reg":cap(A[0]),
       "single-reseat-third-octave-reg":cap(smooth(A[0])),
       "train8-mean-plain-inverse":1/mu,
       "train8-mean-reg-no-smoothing":cap(mu),
       "train8-third-octave-regularized-per-ear":cap(s),
       "train8-third-octave-regularized-shared-ears":np.tile(cap(s.mean(axis=0)),(2,1))}
    return reference,d
def rms(A,G,band):
    # Compute dB separately on normalized magnitudes and gains,
    # independently from the parent's magnitude product.
    b=(freq>=band[0])&(freq<=band[1]);w=1/freq[b];w/=w.sum()
    d=20*(np.log10(A[...,b])+np.log10(G[:,b]))
    return np.sqrt(np.einsum("...k,k->...",d*d,w)).ravel()
train=np.arange(8);test=np.arange(8,12);ref,methods=fit(M,train);A=M/ref
assert np.min(A[...,freq>=100])>0 and np.isfinite(A).all()
# Explicit data-leak perturbation: wildly change held-out values. The
# training reference and ALL seven gains must remain bitwise unchanged.
altered=M.copy();altered[test]*=12345
r2,d2=fit(altered,train);assert r2==ref and all(np.array_equal(d2[k],v) for k,v in methods.items())
ch=csv.DictReader(BASE.open());orig={(r["method"],r["split"],r["band_hz"]):r for r in ch}
deltas=[];maxdiff=0;gainext={};heldout={}
for name,G in methods.items():
    assert np.all(np.isfinite(G)) and np.min(G)>0
    b=(freq>=100)&(freq<=8000)
    gainext[name]=[float(20*np.log10(G[:,b].min())),float(20*np.log10(G[:,b].max()))]
    if name not in ("uncorrected","train8-mean-plain-inverse"):
        assert G.min()>=10**(-12/20) and G.max()<=10**(6/20)
    for split,ids in [("train",train),("held-out",test)]:
        for band in bands:
            v=rms(A[ids],G,band);base=rms(A[ids],methods["uncorrected"],band)
            row=orig[name,split,f"{band[0]}-{band[1]}"]
            for col,val in [("mean_db_rmse",v.mean()),("median_db_rmse",np.median(v)),("worst_db_rmse",v.max())]:
                delta=abs(float(row[col])-float(val));maxdiff=max(delta,maxdiff);assert delta<=5.1e-8
            better=int(np.sum(v<base-1e-12));worse=int(np.sum(v>base+1e-12));same=len(v)-better-worse
            assert better==int(row["improved_ear_reseatings"]) and len(v)==int(row["total"])
            if split=="held-out" and band in [(100,500),(100,8000)]:
                heldout[f"{name}:{band[0]}-{band[1]}"]={"mean":float(v.mean()),"worst":float(v.max()),"improved":better,"worse":worse,"equal":same}
# Robustness: all 495 possible 8/4 partitions of the SAME 12 records.
# Not new data, not independent samples, not parameter tuning.
names=("uncorrected","train8-mean-plain-inverse","train8-mean-reg-no-smoothing","train8-third-octave-regularized-per-ear","train8-third-octave-regularized-shared-ears")
scores={k:[] for k in names}
for hold in itertools.combinations(range(12),4):
    ids=np.array(hold);tr=np.array([i for i in range(12) if i not in hold])
    r,gs=fit(M,tr)
    for k in names:scores[k].append(float(rms(M[ids]/r,gs[k],(100,8000)).mean()))
splits={k:{"mean":float(np.mean(v)),"min":float(np.min(v)),"max":float(np.max(v))} for k,v in scores.items()}
wins={}
for k in names[1:]:wins[k]=sum(x<y for x,y in zip(scores[k],scores["uncorrected"]))
wins["smoothed_beats_unsmoothed"]=sum(x<y for x,y in zip(scores[names[3]],scores[names[2]]))
wins["shared_beats_per_ear"]=sum(x<y for x,y in zip(scores[names[4]],scores[names[3]]))
out={"data_sha256":SHA,"source_shape":list(ir.shape),"rate_hz":float(fs.item()),"delay":[float(x) for x in delay.flat],
     "training_only_reference":float(ref),"heldout_perturbation_no_leak":True,"rows_reconciled":len(orig),
     "max_csv_aggregate_error":maxdiff,"gain_range_db":gainext,"heldout":heldout,"partition_count":495,
     "overlapping_partitions_descriptive_only":splits,"partition_improvement_counts":wins}
# Cross-model check, with training references specific to the target
# model and fixed donor gain curves. No test-side refitting or normalization.
hdp=Path(sys.argv[3] if len(sys.argv)>3 else "../fabian-hpir/sources/hpir-fabian.sofa")
assert hashlib.sha256(hdp.read_bytes()).hexdigest()=="e46dacf9e39b8fa36f963630b8ef5e1cfaeac804f1ab3f0b0eaa8342e5379434"
f=h.H5Fopen(str(hdp).encode(),0,0);assert f>=0
try:hd=load(b"Data.IR");hfs=load(b"Data.SamplingRate");hdelay=load(b"Data.Delay")
finally:assert h.H5Fclose(f)>=0
assert hd.shape==ir.shape and hfs.item()==fs.item() and np.all(hdelay==0) and np.isfinite(hd).all()
H=np.abs(np.fft.fft(hd,axis=-1)[...,:2049])
href,hmethods=fit(H,train)
# Retest donor independence under simultaneous changes to both holdouts.
H2=H.copy();H2[test]*=0.0001
hr2,hg2=fit(H2,train)
assert hr2==href and all(np.array_equal(hg2[k],v) for k,v in hmethods.items())
main_key="train8-third-octave-regularized-per-ear"
crossbase=Path(sys.argv[4] if len(sys.argv)>4 else "../fabian-superlux/cross-summary.csv")
orig_cross={(r["tested_model"],r["filter_training_model"],r["band_hz"]):r for r in csv.DictReader(crossbase.open())}
cross={}; crossdiff=0
for name,A0,own,other in [("HD650",H/href,hmethods[main_key],methods[main_key]),("Superlux",A,methods[main_key],hmethods[main_key])]:
    flat=np.ones_like(own)
    for label,g in [("none",flat),("own",own),("other",other)]:
        for band in bands:
            base=rms(A0[test],flat,band);v=rms(A0[test],g,band)
            key=(name,label,f"{band[0]}-{band[1]}");row=orig_cross[key]
            for col,value in [("mean_db_rmse",v.mean()),("worst_db_rmse",v.max())]:
                delta=abs(float(row[col])-float(value));crossdiff=max(crossdiff,delta);assert delta<=5.1e-8
            better=int(np.sum(v<base-1e-12));worse=int(np.sum(v>base+1e-12));same=len(v)-better-worse
            assert better==int(row["improved_vs_baseline_count"]) and len(v)==int(row["total"])
            cross[":".join(key)]={"mean":float(v.mean()),"worst":float(v.max()),"better":better,"worse":worse,"same":same}
out["cross"]={"reference_HD650":float(href),"reference_Superlux":float(ref),"rows_reconciled":len(orig_cross),
              "max_csv_error":crossdiff,"summary":cross,"no_test_donor_leak":True}
Path("audit.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out,indent=2))
