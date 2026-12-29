// Frozen independent scalar integer-envelope workloads prior to any policy runs.
// Actual error saturates selected transition; uncertainty families contain actual transition except explicit breach.
#[derive(Clone,Copy,Debug)]pub struct Case{pub id:&'static str,pub h:usize,pub lead:usize,pub tol:u128,pub direct:u64,pub compact:u64,pub setup:u64,pub exit:u64,pub forecast:u64,pub pattern:u8}
pub const CASES:[Case;10]=[
Case{id:"stable_long",h:35,lead:2,tol:60,direct:12,compact:4,setup:16,exit:8,forecast:25,pattern:0},
Case{id:"short_unknown",h:4,lead:2,tol:60,direct:12,compact:4,setup:24,exit:8,forecast:25,pattern:0},
Case{id:"long_underforecast",h:40,lead:2,tol:90,direct:11,compact:3,setup:18,exit:8,forecast:2,pattern:0},
Case{id:"slow_accumulate",h:30,lead:3,tol:18,direct:12,compact:3,setup:10,exit:8,forecast:20,pattern:1},
Case{id:"bounded_churn",h:24,lead:2,tol:28,direct:13,compact:3,setup:9,exit:6,forecast:18,pattern:2},
Case{id:"gain_switch",h:26,lead:3,tol:45,direct:12,compact:2,setup:12,exit:7,forecast:30,pattern:3},
Case{id:"long_lead",h:30,lead:5,tol:25,direct:10,compact:2,setup:8,exit:9,forecast:20,pattern:1},
Case{id:"zero_lead",h:24,lead:0,tol:15,direct:10,compact:3,setup:8,exit:4,forecast:12,pattern:2},
Case{id:"unsafe_entry",h:16,lead:4,tol:10,direct:10,compact:2,setup:8,exit:5,forecast:10,pattern:4},
Case{id:"family_breach",h:20,lead:3,tol:30,direct:10,compact:2,setup:8,exit:5,forecast:30,pattern:5},
];
pub type T=(u128,u128,u128);
pub fn family(c:Case)->Vec<T>{match c.pattern{0=>vec![(1,1,1)],1=>vec![(1,1,3)],2=>vec![(1,1,1),(1,1,5)],3=>vec![(1,2,1),(2,1,3)],4=>vec![(2,1,4)],5=>vec![(1,1,2)],_=>unreachable!()}}
pub fn actual(c:Case,t:usize,seed:usize)->T{let f=family(c);if c.pattern==5&&t==10{return (5,1,24)} f[(t*7+seed)%f.len()]}
pub fn cost(c:Case,t:usize)->(u64,u64){if c.pattern==2&&t%6>=4{(c.direct,c.direct+2)}else{(c.direct,c.compact)}}
