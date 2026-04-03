pub mod observer;
pub mod planner;
pub mod tools;

use crate::contracts::{Contract, OsCont};
use std::collections::HashMap;

pub use observer::{
    NumDeterObs, NumDeterObsBasic, NumLlmMObs, NumLlmMObsBasic, NumPronObs, NumPronObsBasic,
    Observer, StrDeterObs, StrDeterObsBasic, StrLLmObs, StrLLmObsBasic,
};
pub use planner::Planner;

pub trait Agent {}
pub struct SmartFactor<C: Contract, O: Observer + Fn(), P: Planner + Fn()> {
    pub observer: Vec<O>,
    pub Planner: P,
    pub goal: String,
    pub factor_model: String,
    pub context: HashMap<String, String>,
    pub agent_contracts: [C],
}

impl<C: Contract, O: Observer + Fn(), P: Planner + Fn()> Agent for SmartFactor<C, O, P> {}
