//! The frontend window of FreeSynergy on Blinc: the live window, the compositor and the Blinc engine in one process.
//!
//! The pieces of the frontend window: the live host over a compositor view and the shared engine. The binary comes with the attach client to
//! the program host (descriptions, records, changes: never a scene); the host owns all state, so closing the window does not end the program.
//! Until then the window is seen in the example `people_sample`, which runs on the fakes of the compositor's kit (SAMPLE DATA).
//!
//! Pattern: Adapter – the live host and the engine port over the compositor.

pub mod host;
pub mod shared;
