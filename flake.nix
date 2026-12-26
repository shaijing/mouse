{
  description = "Mouse scroll reverser for macOS";

  inputs.nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  # 26.05 is the last release supporting Intel Macs.
  inputs.intel.url = "https://channels.nixos.org/nixpkgs-26.05-darwin/nixexprs.tar.zst";

  outputs = { self, nixpkgs, intel, ... }:
    let
      forDarwin = nixpkgs.lib.genAttrs [ "aarch64-darwin" "x86_64-darwin" ];
    in {
      homeManagerModules.default = import ./home-manager.nix self;

      packages = forDarwin (system:
        let
          pkgs = (if system == "x86_64-darwin" then intel else nixpkgs).legacyPackages.${system};
          manifest = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package;
          mouse = pkgs.rustPlatform.buildRustPackage {
            pname = manifest.name;
            inherit (manifest) version;
            src = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            meta.mainProgram = manifest.name;
          };
        in {
          inherit mouse;
          default = mouse;
        });
    };
}
