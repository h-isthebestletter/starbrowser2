{
  inputs = {
    # flake-utils.url = "github:numtide/flake-utils";
    # systems.url = "github:nix-systems/x86_64-linux";
    # flake-utils.inputs.systems.follows = "systems";
    nixpkgs.url = "github:nixos/nixpkgs/nixos-24.05";
    nixpkgs-unstable.url = "github:nixos/nixpkgs/nixos-unstable";
  };

  outputs = {
    self,
    nixpkgs,
    nixpkgs-unstable,
    # flake-utils,
    ...
  }:
  let
    pkgs = import nixpkgs { inherit system; };
    pkgs-unstable = import nixpkgs-unstable { inherit system; };
    system = "x86_64-linux";
  in rec {
    devShells.${system}.default = pkgs.mkShell rec {
      buildInputs = (with pkgs; [
        nushell # shell
        # throw packages here
        cargo
        cmake
        trunk
        lld_18
        # rustc
        # rust.packages.stable.rustPlatform.rustcSrc
        rust-analyzer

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
        exec ${pkgs.nushell}/bin/nu
      '';
      # env vars
      LD_LIBRARY_PATH = "${pkgs.lib.makeLibraryPath buildInputs}";
      RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustcSrc}";
    };
    # packages.${system}.default = pkgs.stdenv.mkDerivation {
    #   src = ./.;
    #   name = "notanstar";
    #   inherit system;
    #   nativeBuildInputs = with pkgs; [
    #     cargo git libxkbcommon libGL sqlite wayland xorg.libXcursor xorg.libXrandr xorg.libXi xorg.libX11
    #   ];
    #   buildPhase = ''
    #     export HOME=$(pwd)
    #     git clone https://github.com/h-isthebestletter/notan.git
    #     cargo build -r
    #   '';
    #   installPhase = ''
    #     mkdir -p $out/bin
    #     cp target/release/notanstar $out/bin/notanstar
    #     chmod +x $out
    #   '';
    # };
  };
}
