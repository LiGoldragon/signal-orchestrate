{
  description = "Generated Orchestrate contract on the shared build base";
  inputs.base.url = "github:LiGoldragon/build-base";
  outputs = { self, base }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    memberChecks = { check, ... }: { signal-orchestrate = check "signal-orchestrate" [ "datom" ]; };
    extraChecks = { pkgs, toolchain, ... }: {
      # Every target is rustfmt-clean, as `cargo fmt --check` reads it from the
      # manifest: its files and its edition.
      fmt = pkgs.runCommand "signal-orchestrate-format" { nativeBuildInputs = [ toolchain ]; } ''
        export HOME="$TMPDIR"
        cd ${./.}
        cargo fmt --check
        touch $out
      '';
    };
  };
}
