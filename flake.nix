{
  description = "Generated Orchestrate contract on the shared build base";
  inputs.base.url = "github:LiGoldragon/build-base";
  outputs = { self, base }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    memberChecks = { check, ... }: { signal-orchestrate = check "signal-orchestrate" [ "datom" ]; };
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "signal-orchestrate-format" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2021 --check ${./src}/lib.rs ${./build.rs} ${./tests}/*.rs
        touch $out
      '';
    };
  };
}
