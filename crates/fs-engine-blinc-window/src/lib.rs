//! The frontend window of FreeSynergy on Blinc: the live window, the compositor and the Blinc engine in one process.
//!
//! Today the window runs on sample data (the fakes of the compositor's kit); the attach client to the program host (descriptions, records,
//! changes: never a scene) replaces them, and the host owns all state, so closing the window does not end the program.
//!
//! Pattern: Facade – one start function over the live host, the shared engine and the sample builder.

pub mod host;
pub mod sample;
mod sample_data;
pub mod shared;
