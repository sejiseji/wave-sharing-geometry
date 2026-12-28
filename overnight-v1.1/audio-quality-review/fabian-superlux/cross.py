"""Model transfer negative control, same measured FABIAN simulator, no playback."""
import ctypes as C, hashlib, sys
from pathlib import Path
import numpy as np
h=C.CDLL("libhdf5_serial.so.310"); hl=C.CDLL("libhdf5_serial_hl.so.310")
hid=C.c_int64
h.H5Fopen.argtypes=[C.c_char_p,C.c_uint,hid]; h.H5Fopen.restype=hid
h.H5Fclose.argtypes=[hid]; h.H5Fclose.restype=C.c_int
hl.H5LTget_dataset_ndims.argtypes=[hid,C.c_char_p,C.POINTER(C.c_int)]
hl.H5LTget_dataset_info.argtypes=[hid,C.c_char_p,C.POINTER(C.c_uint64),C.POINTER(C.c_int),C.POINTER(C.c_size_t)]
hl.H5LTread_dataset_double.argtypes=[hid,C.c_char_p,C.POINTER(C.c_double)]
def acquire(p,sha):
    p=Path(p); assert hashlib.sha256(p.read_bytes()).hexdigest()==sha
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
    assert ir.shape==(12,2,4096) and np.isfinite(ir).all() and float(fs[0])==44100 and np.all(delay==0)
    return np.abs(np.fft.rfft(ir,axis=-1))
freq=np.fft.rfftfreq(4096,1/44100)
modelA=acquire(sys.argv[1] if len(sys.argv)>1 else '../fabian-hpir/sources/hpir-fabian.sofa','e46dacf9e39b8fa36f963630b8ef5e1cfaeac804f1ab3f0b0eaa8342e5379434')
modelB=acquire(sys.argv[2] if len(sys.argv)>2 else 'sources/superlux.sofa','516c9c604815a78af86cecc41f2d5ef392c18510de498639de53e7ae036ffd0a')
def train(m):
    ref=np.exp(np.mean(np.log(m[:8][:,:, (freq>=500)&(freq<=2000)])))
    a=m/ref; mean=a[:8].mean(axis=0); smooth=np.ones_like(mean)
    for k,v in enumerate(freq):
        if v>0:
            idx=(freq>=v*2**(-1/6))&(freq<=v*2**(1/6))
            smooth[:,k]=mean[:,idx].mean(axis=1)
    g=np.clip(smooth/(smooth*smooth+.01),10**(-12/20),10**(6/20))
    return ref,a[8:],g
refA,testA,gA=train(modelA)
refB,testB,gB=train(modelB)
def rms(a,g,lo,hi):
    idx=(freq>=lo)&(freq<=hi); w=1/freq[idx]
    z=20*np.log10(np.maximum(a*g[None,:,:],1e-15))
    return np.sqrt(np.sum(w*z[...,idx]**2,axis=-1)/w.sum())
b=[(100,500),(500,2000),(2000,8000),(100,8000)]
rows=['tested_model,filter_training_model,band_hz,mean_db_rmse,worst_db_rmse,improved_vs_baseline_count,total']
print('train-only independent references',refA,refB)
for name,test,own,other in [('HD650',testA,gA,gB),('Superlux',testB,gB,gA)]:
    flat=np.ones_like(own)
    for label,g in [('none',flat),('own',own),('other',other)]:
        for lo,hi in b:
            base=rms(test,flat,lo,hi); v=rms(test,g,lo,hi)
            row=f'{name},{label},{lo}-{hi},{v.mean():.8f},{v.max():.8f},{np.count_nonzero(v<base-1e-12)},{v.size}'
            rows.append(row);print(row)
Path('cross-summary.csv').write_text('\n'.join(rows)+'\n')
