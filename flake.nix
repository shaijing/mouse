{
  description = "Mouse scroll reverser for macOS";

  inputs.nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";

  outputs = { self, nixpkgs, ... }: {
    homeManagerModules.default = import ./home-manager.nix self;

    packages.aarch64-darwin =
      let
        pkgs = nixpkgs.legacyPackages.aarch64-darwin;
        manifest = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package;
        mouse = pkgs.rustPlatform.buildRustPackage {
          pname = manifest.name;
          inherit (manifest) version;
          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ./tests ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          meta.mainProgram = manifest.name;
        };
      in {
        inherit mouse;
        default = mouse;
      };
  };
}
