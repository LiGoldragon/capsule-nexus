{
  description = "Capsule Nexus 1.0.1 — the Nexus that holds the Matrix and its translator that holds herdr";

  inputs = {
    base.url = "github:LiGoldragon/build-base";
    # The generator that regenerates each committed contract for its check.
    ethos-zero = {
      url = "github:LiGoldragon/ethos-zero";
      inputs.base.follows = "base";
    };
  };

  # Every crate, third-party or member, is one buildRustCrate derivation.
  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation. After editing a
  # Cargo.toml or Cargo.lock:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs =
    { self, base, ethos-zero }:
    let
      lib = base.inputs.nixpkgs.lib;
      cargoNix = ./Cargo.nix;
      workspaces = lib.genAttrs base.lib.systems (
        system:
        let
          context = base.lib.contexts.${system};
          pkgs = context.pkgs;
          composed = base.lib.workspace.${system} { inherit cargoNix; };
          generated = composed.workspace;
          # A member built with the features its binaries are written for.
          # Its crates are the base's, under the feature set name this build
          # takes: the daemon's plain, the CLI's datom.
          memberWith = composed.binaries;
          daemon = memberWith "capsule-nexus-daemon" [ ];
          built = memberWith "capsule-nexus-translator" [ "default" "text" ];
          translator = pkgs.runCommand "capsule-translator" { } ''
            mkdir -p "$out/bin"
            cp ${built}/bin/capsule-translator "$out/bin/capsule-translator"
          '';
          cli = pkgs.runCommand "capsule-nexus-cli" { } ''
            mkdir -p "$out/bin" "$out/libexec"
            for executable in capsule capsule-meta capsule-place capsule-configuration; do
              cp ${built}/bin/$executable "$out/bin/$executable"
            done
            cp ${built}/bin/capsule-pair "$out/libexec/capsule-pair-launcher"
          '';
          pair = pkgs.writeShellScriptBin "capsule-pair" ''
            if [[ $# -ne 1 ]]; then
              echo "usage: capsule-pair '<Place>'" >&2
              exit 64
            fi
            exec ${cli}/libexec/capsule-pair-launcher "$1" \
              ${daemon}/bin/capsule-nexus-daemon \
              ${translator}/bin/capsule-translator \
              70000 8388608 25 1048576 64
          '';
          default = pkgs.symlinkJoin {
            name = "capsule-nexus-v0";
            paths = [ daemon translator cli pair ];
          };
        in
        {
          packages = { inherit daemon translator cli pair default; };
          inherit generated;
        }
      );
      workspace = base.lib.workspaceOutputs {
        inherit cargoNix;
        # The tests are written for every feature on, as `cargo test
        # --workspace --all-features` ran them.
        memberChecks =
          { pkgs, workspace, check, ... }:
          lib.mapAttrs (
            name: member:
            let
              packageId = member.packageId;
              features = lib.attrNames (workspace.internal.crates.${packageId}.features or { });
              # The base's own test build, so its dependencies are the base's derivations.
              tests = (check name features).tests;
            in
            pkgs.runCommand "check-${name}" { passthru = { inherit tests; }; } ''
              cp -r ${tests.src} "$NIX_BUILD_TOP/source"
              chmod -R u+w "$NIX_BUILD_TOP/source"
              cd "$NIX_BUILD_TOP/source"
              mkdir -p "$(cat ${tests}/target-tmpdir)"
              for binary in ${tests}/tests/*; do
                echo "running $(basename "$binary")"
                "$binary"
              done
              touch $out
            ''
          ) workspace.workspaceMembers;
        extraChecks =
          { pkgs, workspace, toolchain, doc, ... }:
          let
            lintChecks = lib.listToAttrs (
            lib.concatMap (member: [
              { name = "doc-${member}"; value = doc member (lib.attrNames (workspace.internal.crates.${workspace.workspaceMembers.${member}.packageId}.features or { })) [ "-D" "warnings" ]; }
            ]) (lib.attrNames workspace.workspaceMembers)
          );
            package = (workspaces.${pkgs.stdenv.hostPlatform.system}).packages.default;
            generator = ethos-zero.packages.${pkgs.stdenv.hostPlatform.system}.default;
            # Local imports are resolved across the declarations of one crate.
            # Keep each filename: Ethos maps its stem to its Rust namespace.
            contractGroups = {
              message = [
                { declaration = ./crates/message/ethos/signal.ethos; committed = ./crates/message/src/generated/signal.rs; }
              ];
              harness = [
                { declaration = ./crates/harness/ethos/library.ethos; committed = ./crates/harness/src/generated/library.rs; }
              ];
              contract = [
                { declaration = ./crates/contract/ethos/signal.ethos; committed = ./crates/contract/src/generated/signal.rs; }
                { declaration = ./crates/contract/ethos/meta.ethos; committed = ./crates/contract/src/generated/meta.rs; }
                { declaration = ./crates/contract/ethos/matrix.ethos; committed = ./crates/contract/src/generated/matrix.rs; }
                { declaration = ./crates/contract/ethos/emission.ethos; committed = ./crates/contract/src/generated/emission.rs; }
              ];
              wire = [
                { declaration = ./crates/wire/ethos/public-call.ethos; committed = ./crates/wire/src/public_call.rs; }
                { declaration = ./crates/wire/ethos/public-payload.ethos; committed = ./crates/wire/src/public_payload.rs; }
                { declaration = ./crates/wire/ethos/meta-call.ethos; committed = ./crates/wire/src/meta_call.rs; }
                { declaration = ./crates/wire/ethos/meta-payload.ethos; committed = ./crates/wire/src/meta_payload.rs; }
              ];
            };
            checkGroup = crate: declarations:
              let
                fileName = c: baseNameOf (toString c.declaration);
                roots = pkgs.linkFarm "${crate}-declarations" (map (c: {
                  name = fileName c;
                  path = c.declaration;
                }) declarations);
                generated = pkgs.runCommand "${crate}-contracts" {
                  inherit generator roots;
                  configuration = ./checks/configuration;
                } (builtins.readFile ./checks/generated-contract.sh);
                comparison = c:
                  let name = lib.removeSuffix ".ethos" (fileName c);
                  in lib.nameValuePair "${crate}-${name}-generated" (pkgs.runCommand "${crate}-${name}-generated" { } ''
                    cmp ${generated}/${name}.rs ${c.committed}
                    touch "$out"
                  '');
              in map comparison declarations;
            checked = lib.listToAttrs (lib.concatLists (lib.mapAttrsToList checkGroup contractGroups));
            script =
              name: extra:
              pkgs.runCommand "herdr-${name}"
                ({
                  inherit package;
                  script = ./checks/${name}.sh;
                } // extra)
                ''
                  ${pkgs.bash}/bin/bash "$script" "$package"
                  touch "$out"
                '';
          in
          checked
          // lintChecks
          // {
            fmt = pkgs.runCommand "capsule-nexus-fmt" { nativeBuildInputs = [ toolchain ]; } ''
              export HOME="$TMPDIR"
              cd ${./.}
              cargo fmt --all --check
              touch "$out"
            '';
            generated = pkgs.runCommand "herdr-generated-contracts" {
              contracts = lib.attrValues checked;
            } ''
              for contract in $contracts; do test -e "$contract"; done
              touch "$out"
            '';
            paired-relaunch = script "paired-relaunch" { };
            place-preparation = script "place-preparation" { };
          };
      };
    in
    {
      packages = lib.mapAttrs (system: built: workspace.packages.${system} // built.packages) workspaces;
      inherit (workspace) checks devShells;
    };
}
