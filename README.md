# macOS Mouse Scroll Reverser

Reverse mouse scrolling independently of the trackpad using a Core Graphics event tap.

## Nix profile

The flake supports Apple Silicon Macs only. Enable `nix-command` and `flakes`. From the
repository root, install and run in the foreground with:

```bash
nix profile add .
mouse
```

Use `nix run .` to try it without installing or `nix build .` to build
`./result/bin/mouse`. Press Ctrl-C to stop the foreground process.
To uninstall, run `nix profile remove mouse` (check `nix profile list` if
your checkout has a different name).

Grant the executable access in **System Settings → Privacy & Security →
Accessibility**. Use `realpath "$(command -v mouse)"` to find its Nix store
path. Restart Mouse after granting access. An upgrade can change the path
and require a new grant.

## Home Manager

For automatic startup at login, use Home Manager instead of installing a
second copy in your profile. Add the input to your configuration flake:

```nix
inputs.mouse.url = "github:shaijing/mouse";
```

Include `mouse` in the flake outputs arguments and add these entries to
your Home Manager module list:

```nix
modules = [
  ./home.nix
  mouse.homeManagerModules.default
  {
    services.mouse = {
      enable = true;
      logLevel = "info";
      settings = {
        vertical_reverse = true;
        trackpad_reverse = false;
      };
    };
  }
];
```

Apply your Home Manager configuration. The module installs the package
and manages the user LaunchAgent. Set `services.mouse.enable = false` and
apply again to remove both. To check or restart the service:

```bash
launchctl print "gui/$(id -u)/com.science4ai.mouse"
launchctl kickstart -k "gui/$(id -u)/com.science4ai.mouse"
```

### Logs

The Home Manager agent writes stderr to `~/Library/Logs/mouse.log`.
Set `services.mouse.logLevel` to `off`, `error`, `warn`, `info` (default),
`debug`, or `trace` and apply your configuration. Debug logging includes
the effective scroll settings. Individual scroll events are never logged.

```bash
tail -f ~/Library/Logs/mouse.log
```

For foreground runs, set `RUST_LOG` directly, for example
`RUST_LOG=debug nix run .`. Timestamps use the local time zone with
milliseconds and the UTC offset. The log file is not rotated automatically.
`--check-config` skips runtime logging and prints diagnostics even when
`RUST_LOG=off`.

### Migrating an existing LaunchAgent

Before switching from the old installer, stop the old agent and move its
plist out of LaunchAgents. Only do this for the old, manually installed service.

```bash
plist="$HOME/Library/LaunchAgents/com.science4ai.mouse.plist"
launchctl bootout "gui/$(id -u)" "$plist"
mv -i "$plist" "$HOME/com.science4ai.mouse.plist.backup"
```

Mouse no longer searches beside the executable or in `~/.scripts/mouse/`.
For manually managed settings, copy the old TOML file to the XDG location
before starting the new version:

```bash
dir="${XDG_CONFIG_HOME:-$HOME/.config}/mouse"
mkdir -p "$dir"
cp -i "$HOME/.scripts/mouse/mouse.toml" "$dir/mouse.toml"
mouse --check-config
```

If the old installer created a `~/.scripts/mouse/nix-package` symlink, you can unlink it once
you have retired the old binary.

## Configuration

Home Manager validates `services.mouse.settings` and passes a generated
TOML file to the agent with `--config`. An empty attribute set selects
built-in defaults. Omit `settings` or set it to `null` to use a manually
maintained file. Restart Mouse after editing a manual file.

Mouse reads the first applicable source in this order:

1. `--config <PATH>`
2. `MOUSE_CONFIG`
3. `$XDG_CONFIG_HOME/mouse/mouse.toml` (normally `~/.config/mouse/mouse.toml`)

A missing explicit file is an error. If the XDG file is absent and no path
was specified, Mouse uses these defaults:

```toml
vertical_reverse = true
horizontal_reverse = false
scroll_sensitivity = 1
mouse_reverse = true
trackpad_reverse = false
```

All fields are optional. The four switches accept booleans only.
`scroll_sensitivity` accepts integers from 1 to 100 inclusive. Unknown
keys and invalid values stop startup.

```bash
mouse --check-config
mouse --help
mouse --version
mouse --config ./mouse.toml --check-config
nix run . -- --config ./mouse.toml --check-config
```

The check prints the selected path or reports built-in defaults. It exits
without opening an event tap or requiring Accessibility access. Exit codes
are 0 for success, 2 for argument or configuration errors, and 1 if normal
startup fails to create the event tap.

## Build with Cargo

```bash
cargo build --release --locked
./target/release/mouse
```
