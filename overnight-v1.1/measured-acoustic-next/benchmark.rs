// Private numeric test of same measured digital IR, no sound output.
use std::{collections::BTreeMap,fs,time::Instant,hint::black_box};
fn u16le(b:&[u8])->u16{u16::from_le_bytes(b.try_into().unwrap())}
fn u32le(b:&[u8])->u32{u32::from_le_bytes(b.try_into().unwrap())}
fn read_ir(p:&str)->Vec<i64>{
    let b=fs::read(p).unwrap();
    assert_eq!(&b[..4],b"RIFF");assert_eq!(&b[8..12],b"WAVE");
    let mut i=12;let mut format=None;let mut data=None;
    while i+8<=b.len(){
        let n=u32le(&b[i+4..i+8]) as usize;let c=&b[i+8..i+8+n];
        if &b[i..i+4]==b"fmt "{format=Some((u16le(&c[0..2]),u16le(&c[2..4]),u32le(&c[4..8]),u16le(&c[14..16])));}
        if &b[i..i+4]==b"data"{data=Some(c);}
        i+=8+n+(n%2);
    }
    assert_eq!(format,Some((1,1,96000,24)));
    let d=data.unwrap();assert_eq!(d.len()%3,0);
    d.chunks_exact(3).map(|c|{
        (i32::from_le_bytes([0,c[0],c[1],c[2]])>>8) as i64
    }).collect()
}
fn pulses(m:usize)->Vec<i64>{(0..m).map(|j|((j as i64*19+11)%17)-8).collect()}
fn events(n:usize)->Vec<(usize,i64)>{(0..n).map(|i|{
    let d= if i==1 {0} else {i*3079};
    (d,[-2,3,1,-1][i%4])
}).collect()}
fn output_len(k:&[i64],h:&[i64],e:&[(usize,i64)])->usize{
    k.len()+h.len()-1+e.iter().map(|(d,_)|d).max().unwrap()
}
fn accum(out:&mut [i64],offset:usize,g:i64,seq:&[i64]){
    if g!=0{
        for (y,x) in out[offset..offset+seq.len()].iter_mut().zip(seq){*y+=g* *x;}
    }
}
fn direct(k:&[i64],h:&[i64],e:&[(usize,i64)])->Vec<i64>{
    // Aggregate event input exactly at each sample, then direct FIR. No
    // cached h*k; repeated/overlapping input times are combined fairly.
    let mut f=BTreeMap::new();
    for &(d,g) in e{
        for (i,&x) in h.iter().enumerate(){*f.entry(d+i).or_insert(0i64)+=g*x;}
    }
    let mut y=vec![0;output_len(k,h,e)];
    for (d,g) in f{accum(&mut y,d,g,k);}
    y
}
fn prep(k:&[i64],h:&[i64])->Vec<i64>{
    let mut t=vec![0;k.len()+h.len()-1];
    for (i,&g) in h.iter().enumerate(){accum(&mut t,i,g,k);}
    t
}
fn decode(t:&[i64],e:&[(usize,i64)])->Vec<i64>{
    let mut y=vec![0;t.len()+e.iter().map(|(d,_)|d).max().unwrap()];
    for &(d,g) in e{accum(&mut y,d,g,t);}
    y
}
fn raw_events(k:&[i64],h:&[i64],e:&[(usize,i64)])->Vec<i64>{
    // Independent unaggregated event expansion as another reference.
    let mut y=vec![0;output_len(k,h,e)];
    for &(d,g) in e{
        for (i,&x) in h.iter().enumerate(){accum(&mut y,d+i,g*x,k);}
    }
    y
}
fn median(v:&mut [f64])->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn main(){
    let ks=[read_ir("data-local/x06y06.wav"),read_ir("data-local/x06y07.wav")];
    println!("ir\tlen\tfirst_nonzero\tpeak_abs_count\trms_count");
    for (idx,k) in ks.iter().enumerate(){
        assert_eq!(k.len(),192000);
        let a=k.iter().position(|x|*x!=0).unwrap();
        let p=k.iter().map(|x|x.abs()).max().unwrap();
        let rms=(k.iter().map(|x|(*x as f64).powi(2)).sum::<f64>()/k.len() as f64).sqrt();
        println!("{}\t{}\t{}\t{}\t{:.4}",idx,k.len(),a,p,rms);
    }
    let changed=ks[0].iter().zip(&ks[1]).filter(|(a,b)|a!=b).count();
    let maximum=ks[0].iter().zip(&ks[1]).map(|(a,b)|(a-b).abs()).max().unwrap();
    println!("wrong_location_trace_mismatches\t{}\tmax_abs_count\t{}",changed,maximum);
    assert!(changed>0);
    println!("ir\ttemplate\tevents\toutput_samples\tmax_abs_count\tdirect_ms_median\tprepare_ms_median\tdecode_ms_median\tprep_decode_ms_sum\terr_count");
    for (idx,k) in ks.iter().enumerate(){
        for (m,n) in [(1,1),(64,1),(64,12),(64,48)]{
            let h=pulses(m);let e=events(n);
            // Check an i64 bound before executing all exact accumulations.
            let kmax=k.iter().map(|x|x.abs()).max().unwrap() as i128;
            let hsum=h.iter().map(|x|x.abs() as i128).sum::<i128>();
            let gsum=e.iter().map(|(_,g)|g.abs() as i128).sum::<i128>();
            assert!(kmax*hsum*gsum<i64::MAX as i128);
            let expected=raw_events(k,&h,&e);
            let mut dms=vec![];let mut pms=vec![];let mut rms=vec![];
            for _ in 0..5{
                let s=Instant::now();let d=black_box(direct(k,&h,&e));dms.push(s.elapsed().as_secs_f64()*1e3);
                let s=Instant::now();let p=black_box(prep(k,&h));pms.push(s.elapsed().as_secs_f64()*1e3);
                let s=Instant::now();let r=black_box(decode(&p,&e));rms.push(s.elapsed().as_secs_f64()*1e3);
                assert_eq!(d,expected);assert_eq!(r,expected);
            }
            let p=median(&mut pms);let r=median(&mut rms);
            println!("{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t0",
                idx,m,n,expected.len(),expected.iter().map(|x|x.abs()).max().unwrap(),median(&mut dms),p,r,p+r);
        }
    }
}
