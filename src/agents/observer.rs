use crate::{agents::Agent, eventloop::EngState};
use std::ops::Fn;

pub trait Observer {
      type State<'a, A: Agent>: dyn EngState<'a, A>;
      fn observe<'a, A: Agent>(&self, state: &mut Self::State<'a, A>);
  }

impl<F> Observer for F
where
    F: Fn(),
{
    type ExtState<'a, A: Agent> = EngState<'a, A>;

    fn observe(&self, eng_state: ExtState) {
        (self)()
    }
}

pub struct NumDeterObsBasic;
pub enum NumDeterObs {
    Basic(NumDeterObsBasic),
}

pub struct NumPronObsBasic;
pub enum NumPronObs {
    Basic(NumPronObsBasic),
}

pub struct NumLlmMObsBasic;
pub enum NumLlmMObs {
    Basic(NumLlmMObsBasic),
}

pub struct StrDeterObsBasic;
pub enum StrDeterObs {
    Basic(StrDeterObsBasic),
}

pub struct StrLLmObsBasic;
pub enum StrLLmObs {
    Basic(StrLLmObsBasic),
}

impl Observer for NumDeterObs {
    type State<'a, A: Agent> = ObserverState<'a, A>;
}
impl Observer for NumPronObs {
    type State<'a, A: Agent> = ObserverState<'a, A>;
}
impl Observer for NumLlmMObs {
    type State<'a, A: Agent> = ObserverState<'a, A>;
}
impl Observer for StrDeterObs {
    type State<'a, A: Agent> = ObserverState<'a, A>;
}
impl Observer for StrLLmObs {
    type State<'a, A: Agent> = ObserverState<'a, A>;
}
