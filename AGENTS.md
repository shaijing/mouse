# AGENTS.md

Guidance for coding agents working in this repository.

## Build Commands

```bash
cargo build          # Debug build
cargo build --release  # Release build (required for deployment as LaunchAgent)
cargo test           # Run tests
cargo run            # Run in debug mode
```

## Architecture

This is a macOS mouse scroll reverser tool that intercepts scroll events via Core Graphics event taps and reverses their direction based on user configuration.

**Main modules:**

- `src/cli.rs` - Use clap derive for `--config`, `--check-config`, `--help` and `--version`.

- `src/main.rs` - Event tap implementation using `CGEventTap` to intercept `ScrollWheel` events at HID level. Distinguishes between mouse (non-continuous) and trackpad (continuous) events via `SCROLL_WHEEL_EVENT_IS_CONTINUOUS` field. The callback applies device and axis settings. Configuration checks exit before event tap creation.

- `src/logging.rs` - Runtime tracing to stderr with local timestamps from Jiff. Keep logging out of the scroll callback.

- `src/config.rs` - TOML configuration parsing via serde. See README.md for the search order and defaults.

## Deployment

The flake exports a macOS package and a Home Manager module for the user LaunchAgent. Mouse needs Accessibility permission to intercept scroll events. See README.md for installation and migration.
