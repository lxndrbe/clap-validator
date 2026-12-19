//! Abstractions for the `background-state-context` draft (CLAP 1.2.9).

use super::Extension;
use crate::plugin::instance::Plugin;
use clap_sys::ext::draft::background_state_context::*;
use std::ffi::CStr;
use std::ptr::NonNull;

/// Query-only. Save/load on a background thread is not exercised yet.
pub struct BackgroundStateContext<'a> {
    _plugin: &'a Plugin<'a>,
    _background_state_context: NonNull<clap_plugin_background_state_context>,
}

impl<'a> Extension for BackgroundStateContext<'a> {
    const IDS: &'static [&'static CStr] = &[CLAP_EXT_BACKGROUND_STATE_CONTEXT];

    type Plugin = &'a Plugin<'a>;
    type Struct = clap_plugin_background_state_context;

    unsafe fn new(plugin: &'a Plugin<'a>, background_state_context: NonNull<Self::Struct>) -> Self {
        Self {
            _plugin: plugin,
            _background_state_context: background_state_context,
        }
    }
}
