{
  pkgs,
  rust-overlay,
  src,
}:
let
  # The fork uses rustc_private and must link against its own pinned nightly.
  toolchain =
    (rust-overlay.lib.mkRustBin { } pkgs).fromRustupToolchainFile
      "${src}/rust-toolchain.toml";
  rustPlatform = pkgs.makeRustPlatform {
    cargo = toolchain;
    rustc = toolchain;
  };
in
rustPlatform.buildRustPackage {
  __structuredAttrs = true;
  pname = "rustfmt";
  version = (pkgs.lib.importTOML "${src}/Cargo.toml").package.version;
  inherit src;
  cargoLock.lockFile = "${src}/Cargo.lock";
  env.CFG_RELEASE_CHANNEL = "nightly";
  doCheck = false;

  # Keep librustc_driver available when invoked outside the build environment.
  postFixup =
    if pkgs.stdenv.hostPlatform.isDarwin then
      ''
        for bin in $out/bin/*; do
          install_name_tool -add_rpath ${toolchain}/lib "$bin"
        done
      ''
    else
      ''
        for bin in $out/bin/*; do
          patchelf --add-rpath ${toolchain}/lib "$bin"
        done
      '';
  meta.mainProgram = "rustfmt";
}
