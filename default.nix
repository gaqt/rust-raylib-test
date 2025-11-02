{ pkgs ? import <nixpkgs> { } }:

pkgs.mkShell {
   buildInputs = with pkgs; [
      clang-tools
      clang
      raylib
      rust-analyzer
      rustc
      rustPlatform.bindgenHook
      cargo
   ];
}
