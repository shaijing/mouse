self:
{ config, lib, pkgs, ... }:
let
  cfg = config.services.mouse;
  format = pkgs.formats.toml { };
  boolean = default: description: lib.mkOption {
    inherit default description;
    type = lib.types.bool;
  };
in {
  options.services.mouse = {
    enable = lib.mkEnableOption "macOS mouse scroll reversal";
    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      description = "Mouse package to run.";
    };
    logLevel = lib.mkOption {
      type = lib.types.enum [ "off" "error" "warn" "info" "debug" "trace" ];
      default = "info";
      description = "Logging level for the Mouse LaunchAgent.";
    };
    settings = lib.mkOption {
      type = lib.types.nullOr (lib.types.submodule {
        options = {
          vertical_reverse = boolean true "Reverse vertical scrolling.";
          horizontal_reverse = boolean false "Reverse horizontal scrolling.";
          mouse_reverse = boolean true "Apply reversal to mouse events.";
          trackpad_reverse = boolean false "Apply reversal to trackpad events.";
          scroll_sensitivity = lib.mkOption {
            type = lib.types.ints.between 1 100;
            default = 1;
            description = "Multiplier for reversed scroll deltas.";
          };
        };
      });
      default = null;
      description = "Agent settings. Use null to read the user's XDG configuration.";
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [ (lib.hm.assertions.assertPlatform "services.mouse" pkgs [ "aarch64-darwin" ]) ];
    home.packages = [ cfg.package ];
    launchd.agents.mouse = {
      enable = true;
      config = {
        Label = "com.science4ai.mouse";
        ProgramArguments = [ (lib.getExe cfg.package) ]
          ++ lib.optionals (cfg.settings != null) [
            "--config"
            (toString (format.generate "mouse.toml" cfg.settings))
          ];
        RunAtLoad = true;
        KeepAlive.SuccessfulExit = false;
        StandardErrorPath = "${config.home.homeDirectory}/Library/Logs/mouse.log";
        EnvironmentVariables = {
          RUST_LOG = cfg.logLevel;
          XDG_CONFIG_HOME = config.xdg.configHome;
        };
      };
    };
  };
}
