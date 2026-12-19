//! Abstractions for the `params-origin` draft (CLAP 1.2.9).

use super::Extension;
use crate::cli::tracing::{Span, record};
use crate::plugin::instance::Plugin;
use crate::plugin::util::clap_call;
use clap_sys::ext::draft::params_origin::*;
use clap_sys::id::clap_id;
use std::ffi::CStr;
use std::ptr::NonNull;

pub struct ParamsOrigin<'a> {
    plugin: &'a Plugin<'a>,
    params_origin: NonNull<clap_plugin_params_origin>,
}

impl<'a> Extension for ParamsOrigin<'a> {
    const IDS: &'static [&'static CStr] = &[CLAP_EXT_PARAMS_ORIGIN];

    type Plugin = &'a Plugin<'a>;
    type Struct = clap_plugin_params_origin;

    unsafe fn new(plugin: &'a Plugin<'a>, params_origin: NonNull<Self::Struct>) -> Self {
        Self { plugin, params_origin }
    }
}

impl ParamsOrigin<'_> {
    /// Origin value for `param_id`, or `None` if the parameter has no origin.
    ///
    /// Must not be called for `CLAP_PARAM_IS_ENUM` parameters.
    pub fn get(&self, param_id: clap_id) -> Option<f64> {
        let params_origin = self.params_origin.as_ptr();
        let plugin = self.plugin.as_ptr();
        let mut value = 0.0f64;

        let span = Span::begin("clap_plugin_params_origin::get", record! { param_id: param_id });
        let result = unsafe {
            clap_call! { params_origin=>get(plugin, param_id, &mut value) }
        };

        if result {
            span.finish(record!(result: value));
            Some(value)
        } else {
            span.finish(record!(result: false));
            None
        }
    }
}
