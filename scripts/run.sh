#!/usr/bin/env bash
# Reproduce every experiment into results/.
#   ARK_MAX_N        largest graph size for build rows and Criterion (default 100000; 1000000 = full run)
#   ARK_SWEEP_N      graph size for the parameter sweep (default min(ARK_MAX_N, 100000))
#   ARK_GRB_THREADS  GraphBLAS thread counts for build rows and the sweep (default 1,2,4)
# Re-execs itself inside a capped scope (4 cores, ~10 GB, low priority) and the nix dev shell.
set -euo pipefail
cd "$(dirname "$0")/.."

# NP_RUNTIME=bwrap: nix-portable's default "nix" runtime cannot nest the mount namespace nix develop needs.
export NP_RUNTIME=${NP_RUNTIME:-bwrap}
if [ -z "${IN_NIX_SHELL:-}" ]; then
  exec systemd-run --user --scope -q -p CPUQuota=400% -p MemoryHigh=9G -p MemoryMax=11G -- \
    nice -n 10 nix --extra-experimental-features 'nix-command flakes' develop -c "$0" "$@"
fi

MAX_N=${ARK_MAX_N:-100000}
SWEEP_N=${ARK_SWEEP_N:-$(( MAX_N < 100000 ? MAX_N : 100000 ))}
THREADS=${ARK_GRB_THREADS:-1,2,4}
export ARK_MAX_N=$MAX_N ARK_GRB_THREADS=$THREADS

mkdir -p results
rm -f results/build.csv results/queries.csv results/criterion.csv
cargo build --release -j 4 --bin experiment
X=target/release/experiment

for topo in chain tree4 diamond8 mixed mixed-cp merge20; do
  for n in 1000 10000 100000 1000000; do
    [ "$n" -le "$MAX_N" ] || continue
    echo "build $topo $n" >&2
    $X build "$topo" "$n" bfs 1
    for t in ${THREADS//,/ }; do $X build "$topo" "$n" grb "$t"; done
  done
done

$X sweep "$SWEEP_N"

rm -rf target/criterion
cargo bench -j 4 --bench queries
# csv_output writes one raw.csv per benchmark: merge them, keeping one header.
find target/criterion -path '*/new/raw.csv' -print0 | sort -z | xargs -0 awk 'FNR > 1 || NR == 1' > results/criterion.csv

{
  date -u +%FT%TZ
  grep -m1 'model name' /proc/cpuinfo
  echo "host_cpus $(grep -c ^processor /proc/cpuinfo) cpus_in_scope $(nproc)"
  rustc --version
  $X env
  echo "git $(git rev-parse --short HEAD 2>/dev/null || echo uncommitted)"
  echo "ARK_MAX_N=$MAX_N ARK_SWEEP_N=$SWEEP_N ARK_GRB_THREADS=$THREADS"
} > results/env.txt
echo "done: results/" >&2
