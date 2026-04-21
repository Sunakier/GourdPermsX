{
  pkgs ? import <nixpkgs> { },
}:
let
  overlaidPkgs = import <nixpkgs> {
    overlays = [ (import <rust-overlay>) ];
  };
  rust = overlaidPkgs.rust-bin.stable.latest.default.override {
    targets = [ "wasm32-wasip2" ];
  };
in
overlaidPkgs.mkShell {
  buildInputs = [ rust ];
}
