{
  pkgs ? import <nixpkgs> {},
}:

pkgs.mkShell {
  packages = with pkgs; [
    rustup
  ];

  nativeBuildInputs = with pkgs; [
    gcc
    # cargo-component, no needed anymore
  ];
}
