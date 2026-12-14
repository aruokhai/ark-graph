{
  description = "ark-graph: GraphBLAS vs BFS over the Arkade transaction DAG";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
  outputs = { nixpkgs, ... }:
    let pkgs = nixpkgs.legacyPackages.x86_64-linux; in {
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = with pkgs; [ cargo rustc clippy rustfmt ];
        # buildInputs so the cc wrapper adds -L and rpath for libgraphblas
        buildInputs = [ pkgs.suitesparse-graphblas ];
      };
    };
}
