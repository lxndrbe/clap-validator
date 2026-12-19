//! Abstractions for the `embedded-hardware` draft (CLAP 1.2.11).

use super::Extension;
use crate::plugin::instance::Plugin;
use clap_sys::ext::draft::embedded_hardware::*;
use std::ffi::CStr;
use std::ptr::NonNull;

/// Query-only wrapper. The host advertises zero devices.
pub struct EmbeddedHardware<'a> {
    _plugin: &'a Plugin<'a>,
    _embedded_hardware: NonNull<clap_plugin_embedded_hardware>,
}

impl<'a> Extension for EmbeddedHardware<'a> {
    const IDS: &'static [&'static CStr] = &[CLAP_EXT_EMBEDDED_HARDWARE];

    type Plugin = &'a Plugin<'a>;
    type Struct = clap_plugin_embedded_hardware;

    unsafe fn new(plugin: &'a Plugin<'a>, embedded_hardware: NonNull<Self::Struct>) -> Self {
        Self {
            _plugin: plugin,
            _embedded_hardware: embedded_hardware,
        }
    }
}
