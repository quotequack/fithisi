{

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
  };

  outputs = { self, nixpkgs }: let
  pkgs = nixpkgs.legacyPackages."x86_64-linux";
  in {
    devShells."x86_64-linux".default = pkgs.mkShell {
      buildInputs =[
        pkgs.alsa-lib
        pkgs.cargo
        pkgs.rustc
        pkgs.xorg.libX11.dev 
        pkgs.xorg.libXtst
        pkgs.xorg.libXi 
        pkgs.libinput.dev 
      ];
      nativeBuildInputs = [ pkgs.pkg-config ];
      env.RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
    };
  };
}
