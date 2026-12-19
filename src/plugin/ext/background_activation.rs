//! Abstractions for the `background-activation` draft (CLAP 1.2.9).

use super::Extension;
use crate::plugin::instance::Plugin;
use clap_sys::ext::draft::background_activation::*;
use std::ffi::CStr;
use std::ptr::NonNull;

/// Presence of the extension is enough for the query test. We do not call
/// `activate_from_background_thread` here — that would change plugin lifecycle
/// from a thread the rest of the validator is not prepared for.
pub struct BackgroundActivation<'a> {
    _plugin: &'a Plugin<'a>,
    _background_activation: NonNull<clap_plugin_background_activation>,
}

impl<'a> Extension for BackgroundActivation<'a> {
    const IDS: &'static [&'static CStr] = &[CLAP_EXT_BACKGROUND_ACTIVATION];

    type Plugin = &'a Plugin<'a>;
    type Struct = clap_plugin_background_activation;

    unsafe fn new(plugin: &'a Plugin<'a>, background_activation: NonNull<Self::Struct>) -> Self {
        Self {
            _plugin: plugin,
            _background_activation: background_activation,
        }
    }
}
