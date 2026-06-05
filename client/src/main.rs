//! Standalone EXE entry point.
//!
//! This is a thin wrapper that delegates to client_main::run().
//! When the client is loaded as a DLL via reflective loading, lib.rs::DllMain
//! is used instead. This EXE entry point exists for development/debugging.

#![allow(non_camel_case_types)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(unused_variables)]
#![allow(clippy::upper_case_acronyms)]
#![allow(clippy::missing_transmute_annotations)]
#![allow(clippy::manual_find)]
#![allow(clippy::field_reassign_with_default)]
#![allow(clippy::type_complexity)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::fn_to_numeric_cast)]

mod bench;
mod conditions;
mod config;
pub mod debug_log;
mod dispatcher;
mod evasion;
mod persistence;
pub mod plugins;
pub mod sleep_obf;
mod sys;
mod transport;
pub mod client_main;

#[cfg(windows)]
pub(crate) struct SchedulerPeriodGuard;

#[cfg(windows)]
impl SchedulerPeriodGuard {
    pub(crate) fn new() -> Self {
        unsafe {
            let _ = windows::Win32::Media::timeBeginPeriod(1);
        }
        Self
    }
}

#[cfg(windows)]
impl Drop for SchedulerPeriodGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Media::timeEndPeriod(1);
        }
    }
}

use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt};

fn main() {
    tracing_subscriber::registry()
        .with(fmt::layer().with_target(false).with_thread_ids(true))
        .init();

    let _ = rustls::crypto::ring::default_provider().install_default();

    client_main::run();
}
