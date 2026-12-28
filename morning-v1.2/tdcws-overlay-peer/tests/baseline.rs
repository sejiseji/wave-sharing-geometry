use tdcws_overlay::{Schedule,direct,observe,Error};
use std::sync::Arc;
type E=Vec<(usize,usize,i64)>;
fn assert_equal(a:&tdcws_overlay::Cache,b:&tdcws_overlay::Cache,n:usize,h:usize,keys:&[(usize,usize)]){for &(s,d)in keys{for t in d..=h{for r in 0..n{assert_eq!(a.get(s,d,r,t),b.get(s,d,r,t));}}}}
#[test]fn temporal_order(){
 let a=Schedule::new(3,vec![vec![(1,0,1),(0,1,1)],vec![(2,1,1),(1,2,1)]]).unwrap();
 let k=[(0,0),(2,0),(0,1)];let c=direct(&a,&k).unwrap();
 assert_eq!(c.get(0,0,2,2),Some(1));assert_eq!(c.get(2,0,0,2),Some(0));assert_eq!(c.get(0,1,1,2),Some(0));
 assert_eq!(c.get(0,0,0,2),Some(-16));assert_eq!(c.get(0,1,0,0),None);
}
#[test]fn weak_deletion_diagonal(){
 let b=Schedule::new(4,vec![vec![(0,0,8),(1,0,1),(2,1,3)];6]).unwrap();
 let mut seq=vec![vec![(0,0,8),(1,0,1),(2,1,3)];6];seq[2]=vec![(0,0,7),(2,1,3),(3,2,1)];
 let a=Schedule::new(4,seq).unwrap();
 let keys=(0..=6).flat_map(|d|(0..4).map(move|s|(s,d))).collect::<Vec<_>>();
 let base=direct(&b,&keys).unwrap();let fresh=direct(&a,&keys).unwrap();let (changed,stats)=base.update(&b,&a).unwrap();
 assert_equal(&changed,&fresh,4,6,&keys);assert!(stats.changed>0&&stats.reused_nonzero>0);assert_eq!(stats.delta_entries,3);
 assert_eq!(stats.samples,stats.possible_changed+stats.reused_zero+stats.reused_nonzero);
 assert_eq!(observe(&a,&[(0,0,3,3),(0,3,0,5)]).unwrap(),[fresh.get(0,0,3,3).unwrap(),fresh.get(0,3,0,5).unwrap()]);
 assert!(matches!(changed.update(&b,&a),Err(Error::WrongOrigin)));
 let restored=changed.update(&a,&b).unwrap().0;assert_equal(&restored,&base,4,6,&keys);
}
#[test]fn boundaries(){
 let a=Schedule::new(1,vec![vec![];3]).unwrap();let c=direct(&a,&[(0,0),(0,3)]).unwrap();
 assert_eq!(c.get(0,0,0,2),Some(-16));assert_eq!(c.get(0,3,0,3),Some(1));
 let same=Schedule::new(1,vec![vec![];3]).unwrap();assert!(matches!(c.update(&same,&a),Err(Error::WrongOrigin)));
 assert!(c.update(&Arc::clone(&a),&same).is_ok());
 assert!(matches!(Schedule::new(1,vec![vec![(0,0,1),(0,0,2)]]),Err(Error::Duplicate)));
 assert!(matches!(direct(&a,&[(0,0),(0,0)]),Err(Error::Duplicate)));
 assert!(matches!(direct(&a,&[(1,0)]),Err(Error::BadKey)));
 assert!(matches!(c.update(&a,&Schedule::new(2,vec![vec![];3]).unwrap()),Err(Error::Incompatible)));
}
#[test]fn overflow(){
 let n=16;let s:E=(0..n).flat_map(|r|(0..n).map(move|c|(r,c,16))).collect();
 let a=Schedule::new(n,vec![s;32]).unwrap();
 assert!(matches!(direct(&a,&[(0,0)]),Err(Error::Overflow)));
 let b=Schedule::new(n,vec![vec![];32]).unwrap();let c=direct(&b,&[(0,0)]).unwrap();
 assert!(matches!(c.update(&b,&a),Err(Error::Overflow)));
 assert_eq!(c.get(0,0,0,2),Some(-16));
}
