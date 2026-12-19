//! Query tests for CLAP 1.2.9–1.2.11 draft extensions.
//!
//! Plugins that do not implement a draft skip. The host advertises the matching
//! host-side drafts so plugins that *do* implement them can call back.

use crate::plugin::ext::background_activation::BackgroundActivation;
use crate::plugin::ext::background_state_context::BackgroundStateContext;
use crate::plugin::ext::embedded_hardware::EmbeddedHardware;
use crate::plugin::ext::flush_events::FlushEvents;
use crate::plugin::ext::params::Params;
use crate::plugin::ext::params_origin::ParamsOrigin;
use crate::plugin::library::PluginLibrary;
use crate::plugin::process::{InputEventQueue, OutputEventQueue};
use crate::tests::TestStatus;
use anyhow::{Context, Result};
use clap_sys::ext::params::CLAP_PARAM_IS_ENUM;
use clap_sys::ext::params::CLAP_PARAM_IS_STEPPED;

pub fn test_params_origin_query(library: &PluginLibrary, plugin_id: &str) -> Result<TestStatus> {
    let plugin = library
        .create_plugin(plugin_id)
        .context("Could not create the plugin instance")?;
    plugin.init().context("Error during initialization")?;

    let params = match plugin.get_extension::<Params>() {
        Some(params) => params,
        None => {
            return Ok(TestStatus::Skipped {
                details: Some(String::from("The plugin does not implement the 'params' extension.")),
            });
        }
    };
    let params_origin = match plugin.get_extension::<ParamsOrigin>() {
        Some(params_origin) => params_origin,
        None => {
            return Ok(TestStatus::Skipped {
                details: Some(String::from(
                    "The plugin does not implement the 'params-origin' draft extension.",
                )),
            });
        }
    };

    let info = params.info()?;
    for (param_id, param) in &info {
        if param.flags & CLAP_PARAM_IS_ENUM != 0 {
            continue;
        }

        let Some(origin) = params_origin.get(*param_id) else {
            continue;
        };

        anyhow::ensure!(
            param.range.contains(&origin),
            "Parameter {param_id} origin {origin} is outside {range:?}",
            range = param.range
        );

        if param.flags & CLAP_PARAM_IS_STEPPED != 0 {
            anyhow::ensure!(
                origin.fract() == 0.0,
                "Parameter {param_id} is stepped but origin {origin} is not an integer"
            );
        }
    }

    Ok(TestStatus::Success { details: None })
}

pub fn test_flush_events_basic(library: &PluginLibrary, plugin_id: &str) -> Result<TestStatus> {
    let plugin = library
        .create_plugin(plugin_id)
        .context("Could not create the plugin instance")?;
    plugin.init().context("Error during initialization")?;

    let flush_events = match plugin.get_extension::<FlushEvents>() {
        Some(flush_events) => flush_events,
        None => {
            return Ok(TestStatus::Skipped {
                details: Some(String::from(
                    "The plugin does not implement the 'flush-events' draft extension.",
                )),
            });
        }
    };

    flush_events.flush(&InputEventQueue::new(), &OutputEventQueue::new());
    plugin.poll_callback(|_| Ok(()))?;

    Ok(TestStatus::Success { details: None })
}

pub fn test_background_activation_query(library: &PluginLibrary, plugin_id: &str) -> Result<TestStatus> {
    let plugin = library
        .create_plugin(plugin_id)
        .context("Could not create the plugin instance")?;
    plugin.init().context("Error during initialization")?;

    match plugin.get_extension::<BackgroundActivation>() {
        Some(_) => Ok(TestStatus::Success { details: None }),
        None => Ok(TestStatus::Skipped {
            details: Some(String::from(
                "The plugin does not implement the 'background-activation' draft extension.",
            )),
        }),
    }
}

pub fn test_background_state_context_query(library: &PluginLibrary, plugin_id: &str) -> Result<TestStatus> {
    let plugin = library
        .create_plugin(plugin_id)
        .context("Could not create the plugin instance")?;
    plugin.init().context("Error during initialization")?;

    match plugin.get_extension::<BackgroundStateContext>() {
        Some(_) => Ok(TestStatus::Success { details: None }),
        None => Ok(TestStatus::Skipped {
            details: Some(String::from(
                "The plugin does not implement the 'background-state-context' draft extension.",
            )),
        }),
    }
}

pub fn test_embedded_hardware_query(library: &PluginLibrary, plugin_id: &str) -> Result<TestStatus> {
    let plugin = library
        .create_plugin(plugin_id)
        .context("Could not create the plugin instance")?;
    plugin.init().context("Error during initialization")?;

    match plugin.get_extension::<EmbeddedHardware>() {
        Some(_) => Ok(TestStatus::Success { details: None }),
        None => Ok(TestStatus::Skipped {
            details: Some(String::from(
                "The plugin does not implement the 'embedded-hardware' draft extension.",
            )),
        }),
    }
}
