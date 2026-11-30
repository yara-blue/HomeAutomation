{
  description = "Home automation system, services and ui/interfaces";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs = {
        nixpkgs.follows = "nixpkgs";
      };
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        buildHaCrate =
          dir:
          let
            workspaceRoot = ./.;
            crateTOML = pkgs.lib.importTOML "${workspaceRoot}/crates/${dir}/Cargo.toml";
            workspaceTOML = pkgs.lib.importTOML "${workspaceRoot}/Cargo.toml";
            rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
            rust = pkgs.makeRustPlatform {
              cargo = rustToolchain;
              rustc = rustToolchain;
            };
          in
          rust.buildRustPackage {
            pname = crateTOML.package.name;
            version = crateTOML.package.version;
            src = workspaceRoot;
            cargoBuildFlags = [
              "--package"
              crateTOML.package.name
            ];
            cargoTestFlags = [
              "--package"
              crateTOML.package.name
            ];
            cargoLock = {
              lockFile = "${workspaceRoot}/Cargo.lock";
              outputHashes = {
                "bme280-0.5.1" = "sha256-EV1V6XeYxjoIwI/mzTJp1CZriYKucCr14SkRWC8DaLE=";
                "byteseries-0.7.1" = "sha256-Gz+uj56L5iCL6gHSEq9uFYLKYUaMXKkhWx8RhNKH77c=";
                "colorimetry-0.0.2" = "sha256-Olxp0GMmUDDfeUiTusScwAidY5POOoe45K8ezAojN4Q=";
                "dbstruct-0.6.0" = "sha256-3ACZN0+MJe3r9l/0/Lif3004D8NlBYs56gH3UQWqotY=";
                "tui-tree-widget-0.23.0" = "sha256-rVHmuBg6x592pNBTzjVbzQ87J8HlbTAY9vz8ZPJwmYc=";
              };
            };

            meta = {
              mainProgram = crateTOML.package.name;
              description = workspaceTOML.workspace.description;
              maintainers = workspaceTOML.workspace.package.authors;
            };
          };
      in
      {
        defaultPackage = buildHaCrate "text-widget";
        brain = buildHaCrate "brain";
        data-server = buildHaCrate "data-server";
        data-store = buildHaCrate "data-store";
        log-store = buildHaCrate "log-store";
        ui = buildHaCrate "ui";

        devShells.default = pkgs.mkShell {
          name = "ha";
          inputsFrom = [ self.text-widget ];
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          CARGO_TERM_COLOR = "always";
        };

      }
    )
    // {
      overlays.default = _: prev: {
        text-widget = self.defaultPackage.${prev.system};
        brain = self.brain.${prev.system};
        data-server = self.data-server.${prev.system};
        data-store = self.data-store.${prev.system};
        log-store = self.log-store.${prev.system};
        ui = self.ui.${prev.system};
      };

      nixosModules.default =
        { ... }:
        {
          imports = [ ./module.nix ];
          nixpkgs.overlays = [ self.overlays.default ];
        };
    };
}
