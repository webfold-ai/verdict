{
  description = "Verdict library checks through the pinned public caretaker/Crane pipeline";

  inputs.tas-nix.url = "git+https://github.com/webfold-ai/caretaker?dir=nix&rev=b8cda7e4590c8aa6576d834c6363a6266ae5b9d8&shallow=1";

  outputs = { self, tas-nix }:
    let
      system = "x86_64-linux";
      lib = tas-nix.inputs.nixpkgs.lib;
      lock = builtins.fromTOML (builtins.readFile ./Cargo.lock);
      manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
      sources = lib.unique (map (p: p.source)
        (builtins.filter (p: lib.hasPrefix "git+" (p.source or "")) lock.package));
      parseSource = source:
        let
          fragment = lib.splitString "#" (lib.removePrefix "git+" source);
        in {
          url = lib.removeSuffix ".git" (lib.head (lib.splitString "?" (lib.head fragment)));
          rev = lib.last fragment;
        };
      gitInputs = builtins.listToAttrs (map (source:
        let git = parseSource source;
        in {
          name = "${git.url}#${git.rev}";
          value = builtins.fetchGit { inherit (git) url rev; shallow = true; };
        }) sources);
      pipeline = tas-nix.lib.mkRustPipeline {
        inherit system gitInputs;
        name = "verdict";
        src = ./.;
        version = manifest.workspace.package.version;
        rustChannel = "1.99.0";
        bins = { };
        denyConfig = ./deny.toml;
        cargoExtraArgs = "--locked --offline";
      };
    in {
      # This is a library workspace: do not demand a nonexistent default binary from the helper.
      packages.${system} = {
        verdict-deps = pipeline.deps;
        default = pipeline.checks.test;
      };
      checks.${system} = pipeline.checks;
      devShells.${system}.default = pipeline.devShell;
    };
}
