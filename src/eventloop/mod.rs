use crate::{
    actions::Action,
    agents::{
        Agent, SmartFactor,
        tools::{AgentTool, Tool, ToolCall, ToolError, ToolMeta, ToolResult},
    },
};
use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex, mpsc};

pub struct EngineConfig {}

pub trait Engine<'a> {
    fn new(cfg: EngineConfig) -> Self;

    fn run();
}

pub struct AsyEngine<'a, A: Agent, S: EngState<'a, A>> {
    channel: (mpsc::Sender<S>, mpsc::Receiver<S>),
    _marker: PhantomData<&'a A>,
}

impl<'a, A: Agent, S: EngState<'a, A>> Engine<'a> for AsyEngine<'a, A, S> {
    fn new(cfg: EngineConfig) -> Self {
        Self {
            channel: mpsc::channel::<S>(),
            _marker: PhantomData,
        }
    }

    fn run() {
        todo!()
    }
}

pub trait EngState<'a, A: Agent> {
    fn new(agent: A, tool_kit: &'a [&'a dyn Tool]) -> Self;
}

pub struct ProtoState<'a, A: Agent> {
    pub agent: A,
    pub tool_kit: &'a [&'a dyn Tool],
    pub llm_inout_log: f64,
    pub action_log: f64,
}

impl<'a, A: Agent> EngState<'a, A> for ProtoState<'a, A> {
    fn new(agent: A, tool_kit: &'a [&'a dyn Tool]) -> Self {
        Self {
            agent,
            tool_kit,
            llm_inout_log: 0.1,
            action_log: 0.1,
        }
    }
}
