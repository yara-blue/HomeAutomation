{
  description = "Home automation system, services and ui/interfaces";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      fenix,
    }:
    let
      pkgs = import nixpkgs {
        system = "x86_64-linux";
      };

      buildHaCrate =
        dir: aarch64:
        let
          workspaceRoot = ./.;
          crateTOML = pkgs.lib.importTOML "${workspaceRoot}/crates/${dir}/Cargo.toml";
          workspaceTOML = pkgs.lib.importTOML "${workspaceRoot}/Cargo.toml";

          rightPkgs = if aarch64 then pkgs.pkgsCross.aarch64-multiplatform-musl else pkgs;

          rustToolchain = fenix.packages.x86_64-linux.fromToolchainFile {
            file = ./rust-toolchain.toml;
            sha256 = "sha256-SDu4snEWjuZU475PERvu+iO50Mi39KVjqCeJeNvpguU=";
          };
          rust = rightPkgs.makeRustPlatform {
            cargo = rustToolchain;
            rustc = rustToolchain;
          };
        in
        rust.buildRustPackage (
          {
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
                "dbstruct-0.6.0" = "sha256-+1iHyMUKGeYjBXA4ezB1geH4K49UoKe9aQqI65e4X1c=";
                "tui-tree-widget-0.23.0" = "sha256-rVHmuBg6x592pNBTzjVbzQ87J8HlbTAY9vz8ZPJwmYc=";
              };
            };

            meta = {
              mainProgram = crateTOML.package.name;
              description = workspaceTOML.workspace.description;
              maintainers = workspaceTOML.workspace.package.authors;
            };
          }
          // pkgs.lib.optionalAttrs aarch64 {
            CARGO_BUILD_TARGET = "aarch64-unknown-linux-musl";
            RUSTFLAGS = "-C relocation-model=static";
            doCheck = false;
          }
        );
    in
    {
      defaultPackage.x86_64-linux = self.text-widget;
      text-widget = buildHaCrate "text-widget" false;
      brain = buildHaCrate "brain" false;
      data-server = buildHaCrate "data-server" false;
      data-store = buildHaCrate "data-store" false;
      log-store = buildHaCrate "log-store" false;
      # TODO: fix this obv
      zigbee-bridge = buildHaCrate "radiator-bridge" false;
      ui = buildHaCrate "ui" false;

      usb-bridge = buildHaCrate "usb-bridge" true;
      desk-sensors = buildHaCrate "desk-sensors" true;

      devShells.default = pkgs.mkShell {
        name = "ha";
        inputsFrom = [ self.text-widget ];
        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        CARGO_TERM_COLOR = "always";
      };

      overlays.default = _: prev: {
        # For x86_64
        text-widget = self.defaultPackage;
        brain = self.brain;
        data-server = self.data-server;
        data-store = self.data-store;
        log-store = self.log-store;
        zigbee-bridge = self.zigbee-bridge;
        ui = self.ui;
        # For aarch64
        usb-bridge = self.usb-bridge;
        desk-sensors = self.desk-sensors;
      };

      nixosModules.default =
        { ... }:
        {
          imports = [ ./module.nix ];
          nixpkgs.overlays = [ self.overlays.default ];
        };
    };
}
