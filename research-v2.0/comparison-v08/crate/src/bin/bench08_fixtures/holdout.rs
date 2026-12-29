// Frozen 2D finite lattice wave-inspired toy; not measured acoustic pressure.
use wsg_dynamic_observation::{Matrix,Rat};
#[derive(Clone,Copy,Debug)]pub struct Case{pub id:&'static str,pub w:usize,pub h:usize,pub steps:usize,pub k:usize,pub recipe:u8,pub geometry:u8,pub gain:bool}
pub const CASES:[Case;9]=[
Case{id:"isolated_rooms_sum",w:4,h:4,steps:10,k:2,recipe:0,geometry:1,gain:false},
Case{id:"local_sparse_corner",w:5,h:5,steps:6,k:2,recipe:1,geometry:1,gain:false},
Case{id:"moving_corridor4",w:5,h:4,steps:10,k:4,recipe:2,geometry:1,gain:false},
Case{id:"moving_corridor8",w:5,h:4,steps:10,k:8,recipe:2,geometry:1,gain:false},
Case{id:"moving_corridor16",w:5,h:4,steps:10,k:16,recipe:2,geometry:1,gain:false},
Case{id:"dense_sensor_panels",w:4,h:4,steps:8,k:4,recipe:3,geometry:0,gain:false},
Case{id:"damped_aggregate",w:4,h:3,steps:10,k:3,recipe:0,geometry:0,gain:false},
Case{id:"switch_gain",w:3,h:3,steps:10,k:3,recipe:2,geometry:1,gain:true},
Case{id:"nonlocal_edges",w:3,h:4,steps:6,k:4,recipe:2,geometry:2,gain:false},
];
pub fn r(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
pub fn fixture(c:Case,seed:usize)->(Vec<Matrix>,Vec<Matrix>,Vec<Vec<Matrix>>,Vec<usize>,Vec<Rat>,Vec<Vec<Rat>>){
let sites=c.w*c.h;let n=sites*2;let mut aa=vec![];let mut bb=vec![];
for t in 0..c.steps{
let mut a=vec![Rat::ZERO;n*n];let mut b=vec![Rat::ZERO;n*2];
for i in 0..sites{
let x=i%c.w;let y=i/c.w;let mut js=vec![];
for j in 0..sites{let xx=j%c.w;let yy=j/c.w;if i==j{continue}
let local=x.abs_diff(xx)+y.abs_diff(yy)==1;
let separated=c.geometry==1&&(x<c.w/2)!=(xx<c.w/2);
if (local&&!separated)||c.geometry==2{js.push(j)}}
let den=if c.geometry==2{32}else{8};let g=if c.gain&&t%3==1{2}else{1};
a[i*n+i]=r(g*(2*den-js.len() as i128),den);for j in js{a[i*n+j]=r(g,den)}
a[i*n+i+sites]=r(-g,1);a[(i+sites)*n+i]=Rat::ONE;
}
b[(c.w+1)*2]=Rat::ONE;b[(sites-2)*2+1]=Rat::ONE;
aa.push(Matrix::new(n,n,a).unwrap());bb.push(Matrix::new(n,2,b).unwrap());
}
let bank=(0..=c.steps).map(|t|(0..c.k).map(|id|{
let rows:Vec<Vec<usize>>=match c.recipe{
0=>{if c.geometry==1{vec![(0..sites).filter(|i|(i%c.w<c.w/2)==(id%2==0)).collect()]}else if id==0{vec![(0..sites).collect()]}else if id==1{vec![(0..sites).collect(),(sites..n).collect()]}else{vec![(sites..n).collect()]}},
1=>vec![vec![id*c.w]],
2=>vec![vec![(id*7+t*3)%sites]],
3=>(id..sites).step_by(2).take(5).map(|i|vec![i]).collect(),
_=>unreachable!()};
let mut m=vec![Rat::ZERO;rows.len()*n];for(k,row)in rows.iter().enumerate(){for&i in row{m[k*n+i]=Rat::ONE}}Matrix::new(rows.len(),n,m).unwrap()
}).collect::<Vec<_>>()).collect::<Vec<_>>();
let route=(0..=c.steps).map(|t|(seed*13+t*7+t*t/3)%c.k).collect();let v=(0..sites).map(|i|r(((i*17+seed*11)%19)as i128-9,32)).collect::<Vec<_>>();let x=v.iter().chain(&v).copied().collect();let u=(0..c.steps).map(|t|vec![r(((t+seed)%5)as i128-2,16),r(((3*t+seed)%7)as i128-3,16)]).collect();
(aa,bb,bank,route,x,u)
}
