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

### Migrating an existing LaunchAgent

Before switching from the old installer, stop the old agent and move its
plist out of LaunchAgents. Only do this for the old, manually installed service.

```bash
plist="$HOME/Library/LaunchAgents/com.science4ai.mouse.plist"
launchctl bootout "gui/$(id -u)" "$plist"
mv -i "$plist" "$HOME/com.science4ai.mouse.plist.backup"
```

Keep your old configuration until you have migrated it. If the old installer
created a `~/.scripts/mouse/nix-package` symlink, you can unlink it once
you have retired the old binary.

## Configuration

Nonempty Home Manager settings generate a TOML file passed to the agent via
`MOUSE_CONFIG`. Omit `settings` to use a manually maintained file.
The default location is `$XDG_CONFIG_HOME/mouse/mouse.toml`, normally
`~/.config/mouse/mouse.toml`. Restart Mouse after editing it.

```toml
vertical_reverse = true
horizontal_reverse = false
scroll_sensitivity = 1
mouse_reverse = true
trackpad_reverse = false
```

All fields are optional and default to the values above. An explicit
`MOUSE_CONFIG` path takes precedence. Without it, Mouse checks the XDG
location, then `mouse.toml` beside the executable, then the legacy
`~/.scripts/mouse/mouse.toml`. Missing files fall back to built-in defaults.
Invalid configuration reports an error and stops startup.

## Build with Cargo

```bash
cargo build --release --locked
./target/release/mouse
```
