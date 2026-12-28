//! The durable write of a whole file, on Linux, macOS and Windows
//! (docs/adr/0066-the-durable-write-and-the-one-writer-lock.md): see [`durable`].
//!
//! No program uses it yet: `pluto-core` takes it when its files, network and clock move behind one
//! door (docs/plan/c1-the-core-behind-one-door.md), in place of its own write, which knows Linux
//! and Android alone.
#![deny(missing_docs, unsafe_code, clippy::expect_used)]

pub mod durable;
