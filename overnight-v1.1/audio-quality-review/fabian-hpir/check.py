import ctypes as C, hashlib, sys
from pathlib import Path
import numpy as np
p=Path(sys.argv[1] if len(sys.argv)>1 else "sources/hpir-fabian.sofa")
assert hashlib.sha256(p.read_bytes()).hexdigest()=="e46dacf9e39b8fa36f963630b8ef5e1cfaeac804f1ab3f0b0eaa8342e5379434"
# Use installed HDF5 C high-level library; read-only, no package installation.
h=C.CDLL("libhdf5_serial.so.310")
hl=C.CDLL("libhdf5_serial_hl.so.310")
hid=C.c_int64
h.H5Fopen.argtypes=[C.c_char_p,C.c_uint,hid]; h.H5Fopen.restype=hid
h.H5Fclose.argtypes=[hid]; h.H5Fclose.restype=C.c_int
hl.H5LTget_dataset_ndims.argtypes=[hid,C.c_char_p,C.POINTER(C.c_int)]
hl.H5LTget_dataset_info.argtypes=[hid,C.c_char_p,C.POINTER(C.c_uint64),C.POINTER(C.c_int),C.POINTER(C.c_size_t)]
hl.H5LTread_dataset_double.argtypes=[hid,C.c_char_p,C.POINTER(C.c_double)]
f=h.H5Fopen(str(p).encode(),0,0); assert f>=0
def read(name):
    nd=C.c_int(); assert hl.H5LTget_dataset_ndims(f,name.encode(),C.byref(nd))>=0
    shape=(C.c_uint64*nd.value)(); typ=C.c_int(); sz=C.c_size_t()
    assert hl.H5LTget_dataset_info(f,name.encode(),shape,C.byref(typ),C.byref(sz))>=0
    a=np.empty(tuple(shape),dtype=np.float64)
    assert hl.H5LTread_dataset_double(f,name.encode(),a.ctypes.data_as(C.POINTER(C.c_double)))>=0
    return a
try:
    ir=read('Data.IR'); fs=read('Data.SamplingRate'); delay=read('Data.Delay')
finally:
    assert h.H5Fclose(f)>=0
print("Data.IR",ir.shape,"SamplingRate",fs,"Delay",delay.shape,delay.min(),delay.max())
print("peaks",np.max(np.abs(ir),axis=-1))
print("finite",np.isfinite(ir).all())
print("min,max",ir.min(),ir.max())
assert ir.shape==(12,2,4096) and float(fs[0])==44100 and np.isfinite(ir).all()
train=np.arange(8); test=np.arange(8,12)
freq=np.fft.rfftfreq(ir.shape[-1],1/float(fs[0]))
m=np.abs(np.fft.rfft(ir,axis=-1))
# Scale reference derived from training only, same for every repetition and ear.
reference=np.exp(np.mean(np.log(m[train][:,:, (freq>=500)&(freq<=2000)])))
a=m/reference
mean=a[train].mean(axis=0)
# 1/3-octave centered box smoothing; average linear magnitudes.
smooth=np.ones_like(mean)
single_smooth=np.ones_like(mean)
for k,v in enumerate(freq):
    if v>0:
        idx=(freq>=v*2**(-1/6))&(freq<=v*2**(1/6))
        smooth[:,k]=mean[:,idx].mean(axis=1)
        single_smooth[:,k]=a[0][:,idx].mean(axis=1)
lam=.01
gmax=10**(6/20); gmin=10**(-12/20)
g=np.clip(smooth/(smooth*smooth+lam),gmin,gmax)
# Alternative common-ears shared magnitude correction uses same train-only normalization.
shared=smooth.mean(axis=0)
gshared=np.broadcast_to(np.clip(shared/(shared*shared+lam),gmin,gmax),mean.shape)
band=(freq>=100)&(freq<=8000)
g_single=np.clip(a[0]/(a[0]**2+lam),gmin,gmax)
# All methods evaluated same held-out four reseatings, both ears, no fit/offset on test.
# Log-frequency weighting approximates an equal octave contribution.
bins=[(100,500),(500,2000),(2000,8000),(100,8000)]
def rms(y,lo,hi):
    b=(freq>=lo)&(freq<=hi)
    w=1/freq[b]
    return np.sqrt(np.sum(w*y[...,b]**2,axis=-1)/w.sum())
print('reference_train_only',reference)
print("method,split,band_hz,mean_db_rmse,median_db_rmse,worst_db_rmse,improved_ear_reseatings,total")
base=20*np.log10(np.maximum(a,1e-15))
methods={'uncorrected':np.ones_like(mean),'single-reseat-reg':g_single,
         'single-reseat-third-octave-reg':np.clip(single_smooth/(single_smooth**2+lam),gmin,gmax),
         'train8-mean-plain-inverse':1/mean,
         'train8-mean-reg-no-smoothing':np.clip(mean/(mean**2+lam),gmin,gmax),
         'train8-third-octave-regularized-per-ear':g,
         'train8-third-octave-regularized-shared-ears':gshared}
rows=[]
for label,G in methods.items():
    print("gain_range_db",label,20*np.log10(G[:,band].min()),20*np.log10(G[:,band].max()))
    y=20*np.log10(np.maximum(a*G[None,:,:],1e-15))
    for split,idx in [('train',train),('held-out',test)]:
        for lo,hi in bins:
            vals=rms(y[idx],lo,hi); prev=rms(base[idx],lo,hi)
            line=f'{label},{split},{lo}-{hi},{vals.mean():.8f},{np.median(vals):.8f},{vals.max():.8f},{np.count_nonzero(vals<prev-1e-12)},{vals.size}'
            print(line);rows.append(line)
Path('summary.csv').write_text('method,split,band_hz,mean_db_rmse,median_db_rmse,worst_db_rmse,improved_ear_reseatings,total\n'+'\n'.join(rows)+'\n')
