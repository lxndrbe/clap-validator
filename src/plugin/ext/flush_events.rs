//! Abstractions for the `flush-events` draft (CLAP 1.2.9).

use super::Extension;
use crate::cli::tracing::Span;
use crate::plugin::instance::Plugin;
use crate::plugin::process::{InputEventQueue, OutputEventQueue};
use crate::plugin::util::{Proxy, clap_call};
use clap_sys::ext::draft::flush_events::*;
use std::ffi::CStr;
use std::ptr::NonNull;

pub struct FlushEvents<'a> {
    plugin: &'a Plugin<'a>,
    flush_events: NonNull<clap_plugin_flush_events>,
}

impl<'a> Extension for FlushEvents<'a> {
    const IDS: &'static [&'static CStr] = &[CLAP_EXT_FLUSH_EVENTS];

    type Plugin = &'a Plugin<'a>;
    type Struct = clap_plugin_flush_events;

    unsafe fn new(plugin: &'a Plugin<'a>, flush_events: NonNull<Self::Struct>) -> Self {
        Self {
            plugin,
            flush_events,
        }
    }
}

impl FlushEvents<'_> {
    /// Flush events on the main thread while the plugin is inactive.
    ///
    /// Spec: `[active ? audio-thread : main-thread]`.
    pub fn flush(&self, input_events: &Proxy<InputEventQueue>, output_events: &Proxy<OutputEventQueue>) {
        self.plugin.status().assert_inactive();

        let flush_events = self.flush_events.as_ptr();
        let plugin = self.plugin.as_ptr();

        unsafe {
            let _span = Span::begin("clap_plugin_flush_events::flush", ());
            clap_call! {
                flush_events=>flush(
                    plugin,
                    Proxy::vtable(input_events),
                    Proxy::vtable(output_events),
                )
            };
        }
    }
}
