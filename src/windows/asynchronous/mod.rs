//! Async serial port backends for Windows.

#[cfg(feature = "async-io")]
mod async_io_impl;
#[cfg(feature = "async-io")]
pub use async_io_impl::*;
