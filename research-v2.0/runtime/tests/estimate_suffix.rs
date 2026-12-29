use std::sync::Arc;
use wsg_dynamic_observation::{Matrix,Model,Timeline,Rat,Strategy,ObservationCache,DynamicError,Error};
fn r(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn z(rows:usize,cols:usize)->Matrix{Matrix::zeros(rows,cols).unwrap()}
fn m(rows:usize,cols:usize,x:&[i128])->Matrix{Matrix::new(rows,cols,x.iter().map(|&v|r(v)).collect()).unwrap()}
fn sensor(n:usize,j:usize)->Matrix{let mut x=vec![Rat::ZERO;n];x[j]=Rat::ONE;Matrix::new(1,n,x).unwrap()}
fn nnz(a:&Matrix)->usize{(0..a.rows()).map(|i|(0..a.cols()).filter(|&j|!a.get(i,j).unwrap().is_zero()).count()).sum()}
fn rng(s:&mut u64)->u64{*s=s.wrapping_mul(6364136223846793005).wrapping_add(1);*s>>32}
fn random(s:&mut u64,rows:usize,cols:usize)->Matrix{
    Matrix::new(rows,cols,(0..rows*cols).map(|_|{
        let u=rng(s)%9;if u<5{Rat::ZERO}else{Rat::new(u as i128-6,2).unwrap()}
    }).collect()).unwrap()
}
#[test]
fn exact_estimate_matches_compiled_counts_and_independent_supports(){
    let mut s=0x17c5u64;let mut cases=0;let mut layers=0;let mut zeros=0;
    for _ in 0..144 {
        let h=(rng(&mut s)%6) as usize;
        let n=(0..=h).map(|_|(rng(&mut s)%8)as usize).collect::<Vec<_>>();
        let u=(0..h).map(|_|(rng(&mut s)%6)as usize).collect::<Vec<_>>();
        let a=(0..h).map(|t|random(&mut s,n[t+1],n[t])).collect::<Vec<_>>();
        let b=(0..h).map(|t|random(&mut s,n[t+1],u[t])).collect::<Vec<_>>();
        let t=Timeline::new(Model::new(a.clone(),b.clone(),n.iter().map(|&n|z(0,n)).collect()).unwrap());
        assert!(!t.structural_index_ready());
        for at in 0..=h{
            let c=(at..=h).map(|t|{let rows=(rng(&mut s)%7)as usize;random(&mut s,rows,n[t])}).collect::<Vec<_>>();
            let e=t.estimate_suffix(at,&c).unwrap();assert!(t.structural_index_ready());
            let cold=t.compile_at(at,c.clone(),Strategy::Coordinate).unwrap();
            let full=t.compile_at(at,c.clone(),Strategy::Full).unwrap();
            let sc=cold.stats();let sf=full.stats();
            assert_eq!(e.coordinate_state_slots,sc.state_sum);assert_eq!(e.full_state_slots,sf.state_sum);
            assert_eq!(e.coordinate_runtime_nonzero,sc.runtime_nonzero);assert_eq!(e.full_runtime_nonzero,sf.runtime_nonzero);
            assert_eq!(e.observation_nonzero,c.iter().map(nnz).sum::<usize>());
            assert_eq!(e.initial_state,n[at]);assert_eq!(e.initial_coordinate,cold.rank_at(at).unwrap());
            assert_eq!(e.layers.len(),h-at+1);assert_eq!(e.at,at);assert_eq!(e.horizon,h);
            let mut keep_next=vec![];
            for i in (at..=h).rev(){
                // Independent Boolean closure (no bit operations).
                let mut keep=vec![false;n[i]];
                for o in 0..c[i-at].rows(){for (j,bit) in keep.iter_mut().enumerate(){if !c[i-at].get(o,j).unwrap().is_zero(){*bit=true}}}
                let(mut fa,mut fb,mut ca,mut cb)=(0,0,0,0);
                if i<h{
                    fa=nnz(&a[i]);fb=nnz(&b[i]);
                    for (row,&k) in keep_next.iter().enumerate(){
                        if k{
                            for (j,bit) in keep.iter_mut().enumerate(){if !a[i].get(row,j).unwrap().is_zero(){*bit=true;ca+=1;}}
                            cb+=(0..u[i]).filter(|&j|!b[i].get(row,j).unwrap().is_zero()).count();
                        }
                    }
                }
                let l=&e.layers[i-at];let nk=keep.iter().filter(|&&v|v).count();
                assert_eq!(l.epoch,i);assert_eq!(l.state_dim,n[i]);assert_eq!(l.retained_coordinates,nk);
                for(j,&v)in keep.iter().enumerate(){assert_eq!(l.retained_coordinate_mask&(1u64<<j)!=0,v)}
                assert_eq!((l.full_a_nonzero,l.full_b_nonzero,l.coordinate_a_nonzero,l.coordinate_b_nonzero),(fa,fb,ca,cb));
                assert_eq!(l.observation_rows,l.zero_observation_rows+l.singleton_observation_rows+l.mixed_observation_rows);
                assert_eq!(l.closure_row_visits,c[i-at].rows()+keep_next.iter().filter(|&&v|v).count());
                assert_eq!(cold.rank_at(i),Some(nk));if nk==0{zeros+=1;}layers+=1;keep_next=keep;
            }
            cases+=1;
        }
    }
    assert!(zeros>0);assert!(cases>300);println!("{cases} suffixes across 144 systems, {layers} layer counts and {zeros} zero-rank layers matched compiled coordinate/full and Boolean support");
}
#[test]
fn exact_duplicate_and_nonlocal_bit63_independent_timelines(){
    let n=64;let mut a=vec![Rat::ZERO;n*n];a[0*n+63]=Rat::ONE;a[63*n+1]=Rat::ONE;
    let a=Matrix::new(n,n,a).unwrap();let b=z(n,0);
    let p=Timeline::new(Model::new(vec![a.clone()],vec![b.clone()],vec![z(0,n);2]).unwrap());
    let q=Timeline::new(Model::new(vec![z(n,n)],vec![b],vec![z(0,n);2]).unwrap());
    let mut rows=vec![Rat::ZERO;5*n];
    rows[n+0]=r(2);rows[n+1]=r(-1);
    rows[2*n+0]=r(2);rows[2*n+1]=r(-1); // exact duplicate of mixed row
    rows[3*n+0]=r(4);rows[3*n+1]=r(-2); // proportional, not equal
    rows[4*n+0]=r(-2); // singleton with non-unit coefficient
    let c=z(0,n);let c2=Matrix::new(5,n,rows).unwrap();
    // Terminal observed coordinate0 requires distant predecessor63 and mixed coordinate1.
    let e=p.estimate_suffix(0,&[c.clone(),c2.clone()]).unwrap();
    assert_eq!(e.zero_observation_rows,1);assert_eq!(e.singleton_observation_rows,1);
    assert_eq!(e.mixed_observation_rows,3);assert_eq!(e.duplicate_observation_rows,1);
    assert_eq!(e.observation_nonzero,7);assert_eq!(e.layers[0].retained_coordinate_mask,1u64<<63);
    assert_eq!(e.layers[0].coordinate_a_nonzero,1);assert_eq!(e.layers[0].full_a_nonzero,2);
    assert!(!q.structural_index_ready());
    let other=q.estimate_suffix(0,&[c,c2]).unwrap();assert_eq!(other.layers[0].retained_coordinates,0);
    assert_eq!(p.estimate_suffix(1,&[sensor(n,1)]).unwrap().layers[0].epoch,1);
}
#[test]
fn malformed_rejected_before_index_and_payload_guard(){
    let t=Timeline::new(Model::new(vec![z(2,2)],vec![z(2,0)],vec![z(0,2);2]).unwrap());
    assert_eq!(t.estimate_suffix(2,&[]).unwrap_err(),DynamicError::InvalidTime);
    assert_eq!(t.estimate_suffix(0,&[z(0,2)]).unwrap_err(),DynamicError::Computation(Error::Shape));
    assert_eq!(t.estimate_suffix(1,&[z(0,1)]).unwrap_err(),DynamicError::Computation(Error::Shape));
    assert!(!t.structural_index_ready());
    let e=t.estimate_suffix(1,&[z(0,2)]).unwrap();assert_eq!(e.layers.len(),1);assert_eq!(e.coordinate_state_slots,0);
    let big=Timeline::new(Model::new(vec![z(64,64);16],vec![z(64,64);16],vec![z(0,64);17]).unwrap());
    let s=vec![z(64,64);17]; // 131072+69632=200704 >200000
    assert_eq!(big.estimate_suffix(0,&s).unwrap_err(),DynamicError::Computation(Error::SizeLimit));
    assert!(!big.structural_index_ready());
    assert_eq!(big.compile_at(0,s,Strategy::Coordinate).unwrap_err(),DynamicError::Computation(Error::SizeLimit));
}
#[test]
fn cache_peek_has_no_lru_or_counter_side_effect(){
    let t=Timeline::new(Model::new(vec![],vec![],vec![z(0,2)]).unwrap());
    let mut c=ObservationCache::new(t,2).unwrap();
    let a=vec![sensor(2,0)];let b=vec![sensor(2,1)];let d=vec![m(1,2,&[1,1])];
    let aa=c.compile_at(0,a.clone(),Strategy::Coordinate).unwrap();
    c.compile_at(0,b.clone(),Strategy::Coordinate).unwrap();
    let stats=c.stats();
    assert!(c.contains(0,&a,Strategy::Coordinate));assert!(!c.contains(0,&a,Strategy::Full));
    assert!(!c.contains(1,&a,Strategy::Coordinate));assert!(!c.contains(0,&[],Strategy::Coordinate));
    assert_eq!(c.stats(),stats);
    c.compile_at(0,d,Strategy::Coordinate).unwrap();
    assert!(!c.contains(0,&a,Strategy::Coordinate));assert!(c.contains(0,&b,Strategy::Coordinate));
    assert!(!Arc::ptr_eq(&aa,&c.compile_at(0,a,Strategy::Coordinate).unwrap()));
}
