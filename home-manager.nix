self:
{ config, lib, pkgs, ... }:
let
  cfg = config.services.mouse;
  format = pkgs.formats.toml { };
in {
  options.services.mouse = {
    enable = lib.mkEnableOption "macOS mouse scroll reversal";
    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      description = "Mouse package to run.";
    };
    settings = lib.mkOption {
      type = format.type;
      default = { };
      description = "TOML settings for the agent. Leave empty to use the user's configuration.";
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [ (lib.hm.assertions.assertPlatform "services.mouse" pkgs lib.platforms.darwin) ];
    home.packages = [ cfg.package ];
    launchd.agents.mouse = {
      enable = true;
      config = {
        Label = "com.science4ai.mouse";
        ProgramArguments = [ (lib.getExe cfg.package) ];
        RunAtLoad = true;
        KeepAlive.SuccessfulExit = false;
        EnvironmentVariables = {
          XDG_CONFIG_HOME = config.xdg.configHome;
        } // lib.optionalAttrs (cfg.settings != { }) {
          MOUSE_CONFIG = toString (format.generate "mouse.toml" cfg.settings);
        };
      };
    };
  };
}
