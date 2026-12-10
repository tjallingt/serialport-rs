//! Async serial port backends for Unix.

#[cfg(feature = "async-io")]
mod async_io_impl;
#[cfg(feature = "async-io")]
pub use async_io_impl::*;
