{
  inputs = {
    flake-utils.url = "github:numtide/flake-utils";
    # systems.url = "github:nix-systems/x86_64-linux";
    # flake-utils.inputs.systems.follows = "systems";
    nixpkgs.url = "github:nixos/nixpkgs/nixos-24.05";
    nixpkgs-unstable.url = "github:nixos/nixpkgs/nixos-unstable";
  };

  outputs = {
    self,
    nixpkgs,
    nixpkgs-unstable,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        pkgs-unstable = import nixpkgs-unstable { inherit system; };
      in rec {
        devShells.default = pkgs.mkShell rec {
          buildInputs = (with pkgs; [
            fish # shell
            # throw packages here
            cargo
            # rustc
            # rust.packages.stable.rustPlatform.rustcSrc
            rust-analyzer
            cmake
            libxkbcommon
            libGL
            sqlite

            # WINIT_UNIX_BACKEND=wayland
            wayland

            # WINIT_UNIX_BACKEND=x11
            xorg.libXcursor
            xorg.libXrandr
            xorg.libXi
            xorg.libX11
          ]) ++ (with pkgs-unstable; [
            rustc
          ]);
          # shell
          shellHook = ''
            echo "cargo version: `${pkgs.cargo}/bin/cargo --version`"
            exec ${pkgs.fish}/bin/fish
          '';
          # env vars
          LD_LIBRARY_PATH = "${pkgs.lib.makeLibraryPath buildInputs}";
          RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustcSrc}";
        };
      }
  );
}
