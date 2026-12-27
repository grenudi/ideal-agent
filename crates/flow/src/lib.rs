//! What stands around the flow's core, each part replaceable (decision
//! 2026-12-27-one-flow-of-messages-a-core-that-knows-nothing-around-it): how names are written in a text (written.rs)
//! and the file the flow is kept in (store.rs). The commands are main.rs; the wire to ntfy is bin/flow-ntfy.rs.
pub mod store;
pub mod written;

idea_pins::realises!(
    idea_pins::ideas::D_2026_12_27_ONE_FLOW_OF_MESSAGES_A_CORE_THAT_KNOWS_NOTHING_AROUND_IT,
    "3ae76b4b3526fbf4"
);
