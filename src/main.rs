mod cli;
mod config;
mod logging;

use crate::config::Config;
use clap::Parser;
use core_foundation::runloop::CFRunLoop;
use core_graphics::event::*;
use std::{env, process::ExitCode};
use tracing::{debug, error, info};

fn main() -> ExitCode {
    let options = cli::Args::parse();
    if !options.check_config {
        logging::init();
        info!(version = env!("CARGO_PKG_VERSION"), "Starting mouse");
    }
    let (config, source) = match Config::load(options.config) {
        Ok(loaded) => loaded,
        Err(err) => {
            if options.check_config {
                eprintln!("mouse: invalid configuration: {err}");
            } else {
                error!(error = %err, "Invalid configuration");
            }
            return ExitCode::from(2);
        }
    };
    if options.check_config {
        match source {
            Some(path) => println!("Valid configuration: {}", path.display()),
            None => println!("Using built-in defaults (no configuration file found)"),
        }
        return ExitCode::SUCCESS;
    }

    match source {
        Some(path) => info!(path = %path.display(), "Configuration loaded"),
        None => info!("Using built-in defaults"),
    }
    debug!(?config, "Active configuration");

    if create_scroll_event_tap(&config).is_err() {
        let exe = env::current_exe().unwrap_or_else(|_| "mouse".into());
        error!(
            executable = %exe.display(),
            "Failed to create the scroll event tap. Run in a logged-in macOS graphical session. \
             Allow the executable in System Settings > Privacy & Security > Accessibility and restart mouse."
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn create_scroll_event_tap(config: &Config) -> Result<(), ()> {
    CGEventTap::with_enabled(
        CGEventTapLocation::HID,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        vec![CGEventType::ScrollWheel],
        |_proxy, _type, event| {
            let new_event = event.to_owned();
            let delta_y =
                event.get_integer_value_field(EventField::SCROLL_WHEEL_EVENT_DELTA_AXIS_1);
            let delta_x =
                event.get_integer_value_field(EventField::SCROLL_WHEEL_EVENT_DELTA_AXIS_2);

            let is_continuous =
                event.get_integer_value_field(EventField::SCROLL_WHEEL_EVENT_IS_CONTINUOUS);

            let should_reverse = if is_continuous != 0 {
                config.trackpad_reverse
            } else {
                config.mouse_reverse
            };

            if should_reverse {
                if config.vertical_reverse {
                    new_event.set_integer_value_field(
                        EventField::SCROLL_WHEEL_EVENT_DELTA_AXIS_1,
                        delta_y.saturating_mul(-config.scroll_sensitivity),
                    );
                }
                if config.horizontal_reverse {
                    new_event.set_integer_value_field(
                        EventField::SCROLL_WHEEL_EVENT_DELTA_AXIS_2,
                        delta_x.saturating_mul(-config.scroll_sensitivity),
                    );
                }
                CallbackResult::Replace(new_event)
            } else {
                CallbackResult::Keep
            }
        },
        || {
            info!("Scroll event tap enabled");
            CFRunLoop::run_current();
        },
    )
}
