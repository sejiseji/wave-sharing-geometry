//! Compile-fail contracts: external callers cannot fabricate typed internals.
//!
//! ```compile_fail
//! use wsg_adaptive_api::*;
//! let fake = Stamp { version:Version(1), instance:1 };
//! ```
//! ```compile_fail
//! use wsg_adaptive_api::*;
//! let fake = DyadicSample { num:0,exp:0 };
//! ```
//! ```compile_fail
//! use wsg_adaptive_api::*;
//! let a=ExactModel::ring(Version(1),3,1,&[],&[]).unwrap();
//! let c=a.contract(ObservationSpec::new(&[0],&[0],2).unwrap()).unwrap();
//! let p=ExactPlan::prepare(&a,&c,ExactMethod::Direct,LogicalBudget(0),None).unwrap();
//! p.query(&c,&[1.0f64]).unwrap();
//! ```
//! ```compile_fail
//! use wsg_adaptive_api::*;
//! let a=ExactModel::ring(Version(1),3,1,&[],&[]).unwrap();
//! let spec=ObservationSpec::new(&[0],&[0],2).unwrap();
//! let c=a.contract(spec).unwrap();
//! let p=CertifiedPlan::prepare(&a,&a,&c,CertifiedMethod::Direct,LogicalBudget(0)).unwrap();
//! ```
