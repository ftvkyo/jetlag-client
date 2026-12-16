let
  sources = import ./npins;
  pkgs = import sources.nixpkgs { };

  # Must match the wasm-bindgen version in Cargo.lock, or wasm-pack downloads its own
  wasm-bindgen-cli = pkgs.buildWasmBindgenCli rec {
    src = pkgs.fetchCrate {
      pname = "wasm-bindgen-cli";
      version = "0.2.127";
      hash = "sha256-di+qBAdd7pENLiIB9CoZoab+W5xeDoByMREcCGTSzWo=";
    };
    cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
      inherit src;
      inherit (src) pname version;
      hash = "sha256-FTv2GZIAQs0ePdIZXIXil7JbZ6kIT05VG6vqC1qNFxQ=";
    };
  };
in
pkgs.mkShell {
  nativeBuildInputs = with pkgs; [
    cargo
    rustc
    wasm-pack
    wasm-bindgen-cli
    llvmPackages.clang-unwrapped # clay compiles its C core for wasm32
    llvmPackages.bintools-unwrapped
    nodejs
  ];
  # The stdenv CC and AR only target the host
  CC_wasm32_unknown_unknown = "clang";
  AR_wasm32_unknown_unknown = "llvm-ar";
}
