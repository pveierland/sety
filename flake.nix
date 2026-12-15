{
  description = "Development tools for sety";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rustfmt = {
      url = "github:pveierland/rustfmt/main";
      flake = false;
    };
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      rustfmt,
      ...
    }:
    let
      eachSystem = nixpkgs.lib.genAttrs [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
    in
    {
      packages = eachSystem (system: {
        rustfmt = import ./nix/rustfmt.nix {
          pkgs = nixpkgs.legacyPackages.${system};
          inherit rust-overlay;
          src = rustfmt;
        };
      });

      formatter = eachSystem (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        pkgs.writeShellApplication {
          name = "treefmt";
          runtimeInputs = [
            pkgs.nixfmt
            self.packages.${system}.rustfmt
          ];
          text = ''exec ${pkgs.lib.getExe pkgs.treefmt} "$@"'';
        }
      );

      devShells = eachSystem (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          formatter = self.packages.${system}.rustfmt;
        in
        {
          default = pkgs.mkShell {
            packages = [
              formatter
              self.formatter.${system}
              pkgs.nixfmt
              pkgs.mdbook
              pkgs.nodejs
              pkgs.cargo
              pkgs.rustc
              pkgs.clippy
              pkgs.rust-analyzer
            ];
            RUSTFMT = pkgs.lib.getExe formatter;
            RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          };
        }
      );
    };
}
