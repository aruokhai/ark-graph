# ark-graph: algebraic vs conventional traversal of the Arkade VTXO graph

A Rust proof of concept that asks one question:

> Can sparse linear algebra (SuiteSparse:GraphBLAS) process Arkade's transaction history more efficiently than conventional graph traversal, particularly when transactions repeatedly split, merge and share ancestry?

The motivating query is: **a transaction spends 10–20 VTXOs; trace its ancestry back to the batch rounds that created the genesis VTXOs.**

It is an experimental baseline, not an optimised engine. Every claim below is backed by a CSV in `results/`. See [Results](#results) for what was measured and [Limitations](#limitations) for what wasn't.

## Graph model

**Vertices are VTXOs** (outpoints, `txid:vout`). **Edges are transactions.** VTXOs get dense indices `0..n`, and the graph is a sparse Boolean adjacency matrix:

```
A[i,j] = true  ⇔  some transaction spends VTXO i and creates VTXO j
```

An Ark transaction spending inputs `I` and creating outputs `O` adds an edge `i → j` for every `i ∈ I`, `j ∈ O`: |I|·|O| edges. A 16-input, 2-output merge adds 32.

**Batch rounds are the origin.** A batch round (commitment tx) creates **genesis VTXOs**, which have no parents. It is modelled flat: the round creates its VTXOs directly, without the VTXO tree. Every Ark tx must spend VTXOs already in the graph, so every ancestry ends at a batch round by construction.

Ancestry is per VTXO. When a split creates `S:0` (Alice) and `S:1` (Bob), the descendants of `S:0` are only what was built from Alice's output, never Bob's branch. In a transaction-level graph they would be mixed together, which is why the vertices are VTXOs.

Over the Boolean semiring (⊕ = OR, ⊗ = AND), with `f` a frontier column vector and `v` the visited set:

```
ancestors:    f₀ = e_x          f_{k+1} = ¬v_k ⊙ (A  ⊕.⊗ f_k)     v_{k+1} = v_k ∨ f_{k+1}
descendants:  f₀ = e_x          f_{k+1} = ¬v_k ⊙ (Aᵀ ⊕.⊗ f_k)     v_{k+1} = v_k ∨ f_{k+1}
```

`(A f)_i = OR_j (A[i,j] AND f_j)` is true exactly when VTXO i is a parent of some frontier VTXO. The iteration stops when `f` is empty, and the result is `v`: every VTXO reachable through at least one edge. `¬v ⊙` is a complemented structural mask, so each VTXO is discovered once.

| Query | Definition |
|---|---|
| `ancestors(x)`, `descendants(x)` | `v` from the iteration above. `x` itself is excluded |
| `common_ancestors(a, b)` | `v(a) ∧ v(b)` (element-wise AND) |
| `union_ancestors(S)` | One multi-source frontier, `f₀ = Σ_{s∈S} e_s`. Seeds are *not* pre-marked as visited, so a seed that is an ancestor of another seed is part of the result |
| **`origin(S)`**: the motivating query | For a transaction's input VTXOs `S`: `ancestry = S ∪ union_ancestors(S)`, plus the genesis VTXOs in it and their batch rounds (`Origin { ancestry, genesis, rounds }`). It works on the inputs of a transaction that hasn't been inserted yet, which is the "check before accepting" case |

Results are sets of VTXOs, never paths. No dense matrix or transitive closure is ever built.

The GraphBLAS calls for each BFS level (`src/grb.rs`):

```
GrB_mxv(next, visited, NULL, GrB_LOR_LAND_SEMIRING_BOOL, A, frontier, GrB_DESC_RSC)   // RSCT0 for Aᵀ
GrB_Vector_nvals(&nv, next)                       // stop when 0
GrB_Vector_assign_BOOL(visited, next, NULL, true, GrB_ALL, n, GrB_DESC_S)
swap(frontier, next)
```

## Implementation

| Part | File | Notes |
|---|---|---|
| Shared VTXO index and validation | `src/lib.rs` (`VtxoIndex`) | Used by both engines, so hashing, mapping and validation cost the same |
| Public API | `src/lib.rs` (`Graph<S: Store>`) | `insert_batch`, `insert_transaction`, `from_transactions`, `ancestors`, `descendants`, `common_ancestors`, `union_ancestors`, `origin` |
| GraphBLAS engine | `src/grb.rs` (`GrbStore`) | Hand-written FFI to SuiteSparse:GraphBLAS 10.5.3 |
| BFS baseline | `src/bfs.rs` (`BfsStore`) | `Vec<Vec<u32>>` parents and children, `VecDeque` BFS, bitset visited set |
| Generator | `src/generator.rs` | Deterministic (splitmix64), topological order |

The engines see only integer vertices and edges. Everything VTXO-specific lives in the shared index.

**Insertion rules** (`VtxoIndex::admit`; a rejected transaction leaves the graph unchanged):
- `insert_batch(tx)`: the outputs become genesis VTXOs of a new round. The inputs are on-chain and not tracked.
- `insert_transaction(tx)` (Ark tx):
  - Every input must be a VTXO already in the graph → otherwise `UnknownVtxo`. That includes a bad `vout`.
  - The input must be unspent, and not listed twice in the same tx → otherwise `DoubleSpend`.
  - The tx must have at least one input → otherwise `NoInputs`.
- Every tx needs at least one output → otherwise `NoOutputs`.
- Inserting a txid that is already in the graph → `Duplicate`.

**GraphBLAS choices:**
- **A is stored twice**: `GxB_BY_COL` for `A × f` and `GxB_BY_ROW` for `Aᵀ × f`. Either way, each product walks only the adjacency of the frontier vertices instead of every row, which is the same reason RedisGraph keeps transposed relation matrices. The cost is 2× matrix memory. The BFS baseline also keeps both directions, so the comparison stays fair.
- **Incremental insert** uses `GrB_Matrix_setElement_BOOL`, which leaves *pending tuples*. Capacity doubles with `GrB_Matrix_resize`. The next operation, or `settle()` (`GrB_Matrix_wait`), assembles the pending tuples; that cost is measured separately.
- **Bulk construction** uses `GrB_Matrix_build_BOOL`.
- **JIT is off** (`GxB_JIT_C_CONTROL = GxB_JIT_OFF`). OR-AND over bool ships as a precompiled kernel, and turning the JIT off avoids compile stalls on first use.
- **Threads**: 1 unless set (`grb::set_threads`). The count is read back and written to every CSV row.
- `ARK_GRB_BURBLE=1` makes GraphBLAS log the kernel it picks for each call.
- **The origin genesis lookup** is a pass over the traversal result, the same code for both engines, so the comparison stays about the traversal.

**Why our own FFI:** `src/grb.rs` declares 19 functions and 9 globals by hand, with values copied from `GraphBLAS.h` 10.5.3. The alternatives were:
- `graphblas_sparse_linear_algebra` / `suitesparse_graphblas_sys`: licensed **CC-BY-NC-4.0** (non-commercial), which rules them out for MIT-licensed arkd, and they build GraphBLAS from source.
- `graphblas-sys` 0.1: targets the 7.4 API and needs libclang.
- `issundb-graphblas-sys`: alpha.

**Dependencies:**
- SuiteSparse:GraphBLAS 10.5.3: Apache-2.0
- `bitcoin` 0.32: CC0
- `criterion` 0.8: MIT/Apache

There is no petgraph: plain adjacency lists make a leaner baseline.

## Synthetic history generator

`generator::generate(topology, n, seed)` returns exactly `n` transactions as `(Kind::Batch | Kind::Ark, bitcoin::Transaction)`, batch rounds included. These are real transactions with real outpoint links, but no scripts or signatures. Every Ark tx spends only VTXOs created earlier, and none twice. Sizes in this README are **transactions**; the VTXO and edge counts are in the CSVs.

| Preset | Shape |
|---|---|
| `chain` | 1 round with 1 VTXO; each tx spends the previous VTXO and creates 1 (depth = n) |
| `tree4` | 1 round with 1 VTXO; each tx spends the oldest unspent VTXO and creates 4 (depth ≈ log₄ n) |
| `diamond8` | Split into 8 → 8 × 1-in/1-out → merge all 8 → repeat |
| `mixed` | Pool of unspent VTXOs. With `p_round=0.01`, a new batch round adds 64 genesis VTXOs. Otherwise an Ark tx: it merges 2..=4 inputs with `p_merge=0.3` and splits into 2..=4 outputs with `p_split=0.3`. Inputs come from the newest `window=64` VTXOs |
| `mixed-cp` | `mixed` with a 1-in/1-out checkpoint tx in front of every input, mirroring arkd's VTXO ← Ark tx ← checkpoint ← prior VTXO. This doubles the depth |
| **`merge20`** | The motivating case: rounds of 128 VTXOs. 1 in 10 Ark txs **merges 10–20 VTXOs**; half split into 2..=4 |

Every knob (`round_size`, `p_round`, `merge_in`, `p_merge`, `split_out`, `p_split`, `window`, `checkpoints`) is in `generator::Mixed`.

## Reproducing

Requirements: Nix with flakes (a nix-portable install works) and Linux x86_64. The flake pins nixpkgs, which pins GraphBLAS 10.5.3, rustc and cargo. Build and run inside the dev shell: the GraphBLAS library and the toolchain come from the same nixpkgs (and glibc).

```sh
nix develop -c cargo test --release          # fixtures + generator + 64-seed randomized equivalence
scripts/run.sh                               # all experiments up to 100k transactions
ARK_MAX_N=1000000 scripts/run.sh             # full grid, including 1M
```

`scripts/run.sh` re-execs itself in a `systemd-run --user --scope` capped at 4 CPUs and 11 GB, under `nice`, inside the nix dev shell. Outputs:

| File | Contents |
|---|---|
| `results/build.csv` | Per engine × threads × topology × n: VTXOs, rounds, edges, bulk build time, incremental insertion (ns/tx), `settle` time, interleaved "check the origin of the tx's inputs, then insert it" (ns/tx), store bytes (`GxB_Matrix_memoryUsage` against `Vec` capacities), index bytes, RSS change. One process per row |
| `results/queries.csv` | Parameter sweep at n=100k:<br>• depth (`window` ∈ {1, 8, 64, 1024, n})<br>• merge frequency (`p_merge` ∈ {0, .1, .3, .6})<br>• merge size (`merge_in` ∈ {2–4, 5–10, 10–20})<br>• union width (1/10/100/1000 seeds)<br>• **origin of 10- and 20-input txs**<br>• chain/tree/diamond/checkpoint graphs<br>• threads ∈ {1, 2, 4}<br>Every row carries the query's BFS levels, max frontier width and result size, and for `common` the Jaccard overlap of the two ancestor sets |
| `results/criterion.csv` | Criterion samples (from `csv_output`'s raw.csv): `{topo}/{n}` × `{op}/{engine}` × `t{threads}`. `origin_merge` is the origin of the inputs of the newest tx with ≥10 inputs (or of the 16 newest VTXOs if there is none) |
| `results/env.txt` | CPU, cores, rustc, GraphBLAS version, git rev, parameters |
| `results/summary.md` | Every table, regenerated by `python3 scripts/summarize.py > results/summary.md` |
| `results/threads.txt`, `results/burble-*.txt` | Thread-scaling probe and GraphBLAS kernel log (commands below) |

Single experiments:

```sh
nix develop -c cargo run --release --bin experiment -- build merge20 100000 grb 1
nix develop -c cargo run --release --bin experiment -- sweep 100000
ARK_MAX_N=10000 nix develop -c cargo bench --bench queries

# thread-scaling probe and kernel log (results/threads.txt, results/burble-*.txt)
ARK_MAX_N=1000000 ARK_BENCH_THREADS=1,2,4 nix develop -c cargo bench --bench queries -- 'tree4/1000000/descendants_root|merge20/1000000/origin_merge'
ARK_GRB_BURBLE=1 ARK_MAX_N=1000000 ARK_BENCH_THREADS=4 nix develop -c cargo bench --bench queries -- 'tree4/1000000/descendants_root/grb'
```

On nix-portable, prefix `nix develop` with `NP_RUNTIME=bwrap` (`scripts/run.sh` does this itself). The default runtime can't create the mount namespace that `nix develop` needs.

## Results

Setup: Intel i7-9700, a scope capped at 4 CPUs, GraphBLAS 10.5.3, rustc 1.99.1 (`results/env.txt`). GraphBLAS runs on 1 thread unless a thread count is given; BFS is always single-threaded. The full tables are in `results/summary.md`; the numbers below are copied from it, from the CSVs, or from `results/threads.txt`.

### Answer: no, not for this workload

On Arkade-shaped histories, GraphBLAS was slower than a plain queue-based BFS for almost every query:
- **Parameter sweep (n=100k):** 8 of the 11,040 GraphBLAS measurements beat BFS.
- **Criterion grid (1k–1M):** 1 of the 168 single-thread cases beat BFS, and that one is an artefact of the baseline (see [below](#the-only-cases-where-graphblas-was-faster)).

The motivating query is the worst kind for GraphBLAS. A VTXO's ancestry is deep and narrow, so the work at each level is tiny, and GraphBLAS has a fixed cost for every level.

### The motivating query: origin of a 10–20-input transaction

**Query alone.** `origin` = ancestry, genesis VTXOs and batch rounds of a new transaction's inputs.

| Measurement | BFS | GraphBLAS | GraphBLAS / BFS |
|---|---|---|---|
| Criterion `merge20` `origin_merge`, 1k txs | 2.22 µs | 42.7 µs | 19× |
| ″ 10k | 1.72 µs | 25.1 µs | 15× |
| ″ 100k | 3 µs | 34.1 µs | 11× |
| ″ 1M (3.27M VTXOs, 10,097 rounds) | 10.9 µs | 68.5 µs | 6.3× |
| Sweep, 10-input txs (all graphs, 320 queries) | 6.38 µs | 183 µs | 33× |
| Sweep, 20-input txs (320 queries) | 11.1 µs | 264 µs | 25× |

The ratio falls at 1M partly because BFS itself slows down, not because GraphBLAS improves (see [the caveat on the BFS baseline](#caveat-the-bfs-baseline-gets-slower-with-graph-size)).

**Check, then insert: the real accept path.** This is the `build.csv` interleaved column: for each Ark transaction, run `origin(inputs)`, then insert the transaction.

| `merge20` txs | BFS per tx | GraphBLAS per tx |
|---|---|---|
| 1k | 2.74 µs | 78.5 µs |
| 10k | 3.79 µs | 671 µs |
| 100k | 9.28 µs | 6.76 ms |
| 1M | 10.5 µs | **81.2 ms** |

This is the largest negative result, and it grows linearly with graph size. `setElement` leaves pending tuples. The next `mxv` must assemble them into the matrix before it can use it, which rewrites the whole matrix (4.7M edges at 1M) on every query that follows an insert. In isolation, a `settle` after 10k inserts costs 204 ms at 1M. Two ways around it were not tested: delta matrices (query `A + ΔA` and merge in the background, as RedisGraph does) and batching inserts between queries.

### Why: a fixed cost per BFS level

Cost per BFS level is median latency / (levels + 1), over ancestors, descendants, union and origin, from the sweep:

| | BFS per level | GraphBLAS per level |
|---|---|---|
| range across sweep groups | 9.45 ns (chain) – 333 ns (merge_size) | 4.38 µs (chain) – 10.6 µs (depth) |

Each GraphBLAS level makes at least three library calls (`mxv`, `nvals`, `assign`). The kernel log (`results/burble-*.txt`) shows two things:
- Each `assign` into the visited vector leaves pending tuples. The next `mxv` assembles them first (`wait:M … N pending`), before it can use visited as its mask.
- Small frontiers take the sparse saxpy path with a hash workspace.

BFS touches only the frontier's adjacency lists, so a level with a handful of VTXOs costs nanoseconds.

### Where the gap narrows

The ratio tracks frontier width. These are the grb/bfs latency ratios from the sweep, bucketed by the query's widest BFS level:

| Max frontier | Queries | t1 | t2 | t4 |
|---|---|---|---|---|
| 1 | 972 | 44× | 49× | 51× |
| 2–10 | 938 | 57× | 62× | 66× |
| 11–100 | 1012 | 47× | 50× | 53× |
| 101–1k | 352 | 24× | 24× | 25× |
| >1k | 180 | 3.9× | 4× | 3.9× |

The same trend across the other sweep parameters:
- **Union width:** 1 seed 67×, 10 seeds 55×, 100 seeds 24×, 1000 seeds 3.3×.
- **Merge size (origin):** 2–4 inputs 28×, 5–10 inputs 20×, 10–20 inputs 16×. Bigger merges mean wider frontiers.
- **Merge frequency (origin):**
  - `p_merge` = 0 → 28×
  - `p_merge` = 0.3 → 30×
  - `p_merge` = 0.6 → 5× (609 µs vs 3.03 ms)
- **Depth:** deeper is worse for GraphBLAS.
  - `window=1`: origin 56×.
  - Chain (1M levels): ancestors 220× (20.1 ms vs 4.39 s) and common 290×.
- **Shared ancestry does not help.** `common_ancestors` gets *worse* as the two ancestor sets overlap more: Jaccard 0 → 37×, up to (0.75, 1] → 94×. The extra cost of a bigger shared set falls on the traversal, not on the intersection.
- **Widest traversal measured:** `tree4` `descendants_root` at 1M visits about 4M VTXOs; there GraphBLAS was 1.6× slower (76 ms vs 121 ms).

### The only cases where GraphBLAS was faster

- **Sweep: 8 of 11,040, all `union_ancestors` with 1000 seeds.**
  - 5 are on `p_merge=0.6` with 4 threads: 0.79–0.93×, BFS 12.4–14.0 ms vs GraphBLAS 10.3–12.0 ms. These queries had a max frontier of 15.3k–16.4k and 173k–178k results.
  - 3 are one query on `window=1024` at 1, 2 and 4 threads: 0.95–0.98× (4.36 ms vs 4.15–4.27 ms).
- **Criterion: `tree4` `descendants_mid` at 1M, 4.22 µs vs 9.43 µs (0.45×).** This is not an algebraic win. The target VTXO is unspent, so the result is empty (the FIFO tree spends only the first ≈1M of 4M VTXOs). The 9.43 µs is BFS allocating its 4M-bit visited bitset; GraphBLAS runs one empty `mxv`.

### Threads

From `results/threads.txt` (Criterion, 1M):

| Query | BFS | GraphBLAS t1 | t2 | t4 |
|---|---|---|---|---|
| `tree4` `descendants_root` (≈4M VTXOs) | 78.9 ms | 121.6 ms | 106.4 ms | 98.2 ms |
| `merge20` `origin_merge` | 11.7 µs | 70.5 µs | 78.6 µs | 81.4 µs |

- Four threads cut the widest traversal by 19%, which still leaves it slower than single-threaded BFS. The kernel log shows why: only the levels with a frontier of 65,536 VTXOs or more ran on 4 threads, and every narrower level stayed on 1 thread.
- On the motivating query, extra threads made GraphBLAS *slower*.
- In the sweep, more threads raised the median ratio in every frontier bucket except >1k, where it stayed at 3.9–4× (table above).

### Memory and construction (1M txs)

| | BFS store | GraphBLAS store | Shared VTXO index | RSS after build, BFS / GraphBLAS |
|---|---|---|---|---|
| `merge20` | 241 MB | 73.7 MB | 323 MB | 591 / 411 MiB |
| `tree4` | 272 MB | 72 MB | 473 MB | 820 / 571 MiB |
| `chain` | 80 MB | 18 MB | 118 MB | 228 / 164 MiB |

- **Memory:** GraphBLAS's two compressed matrices are 3.3–4.4× smaller than the BFS `Vec<Vec<u32>>` lists in every topology. That is mostly a cost of the baseline's layout: two 24-byte `Vec` headers per VTXO come to 157 MB at 3.27M VTXOs (arithmetic, not measured). A CSR baseline would close most of the gap. Either way, the shared index (`HashMap<OutPoint, u32>` and friends) is larger than either store.
- **Bulk build:** mixed results. GraphBLAS was faster on `chain`, `tree4` and `mixed-cp` (e.g. 43.4 ms vs 208 ms on `tree4`) and slower on `diamond8`, `mixed` and `merge20` (562 ms vs 186 ms). Both are dwarfed by building the index (1.02–1.65 s).
- **Incremental insert:** 1.1–2.7 µs/tx for both engines up to 100k. At 1M, GraphBLAS takes 2.0–5.3 µs/tx against 1.4–2.7 µs/tx for BFS, plus `settle` (50–204 ms per 10k inserts).

### Caveat: the BFS baseline gets slower with graph size

The baseline allocates an O(VTXOs) bitset for every query. That is why its small-result latencies grow with n even when the result doesn't: `merge20` `ancestors_deep` takes 139 ns at 1k, 679 ns at 100k and 7.19 µs at 1M. The empty `descendants_mid` above costs 9.43 µs.

A reused, epoch-stamped visited array would remove most of that cost. That would *widen* the gaps at 1M, so the 1M ratios here flatter GraphBLAS.

### Not tested

These were outside the per-query scope and are where an algebraic engine is more likely to pay off. None was measured, so no claim is made for any of them:
- **Batched queries:** the origin of many pending transactions in one `mxm`.
- **Whole-graph computations:** for example, every VTXO's round set as one matrix product.
- **Delta-matrix inserts.**
- **Direction-optimising BFS.**

## Limitations

- **Synthetic data only.** Real Arkade histories may look different: batch sizes, how often users refresh, and fan-in limits from `max_tx_weight`. VTXO refresh in particular bounds how deep a real ancestry gets between rounds, and the generator doesn't model it.
- **Batch rounds are flat.** A round creates its genesis VTXOs directly. arkd's VTXO tree (commitment tx → tree txs → leaves) would add about log₂(round size) levels to every ancestry.
- **A transaction becomes |inputs| × |outputs| edges.** A Boolean matrix can't store a hyperedge, so each tx is expanded into every input→output pair. Memory grows with merge × split size.
- **In memory only.** arkd's `walkVtxoChain` (`internal/core/application/indexer.go`) runs a frontier BFS over *database* lookups. Its cost is dominated by I/O, which this PoC does not model.
- **Plain level-synchronous algebraic BFS.** No direction-optimisation (push/pull), no LAGraph, no custom kernels, no caching or reachability indexes. These are deliberately out of scope.
- **Results depend on SuiteSparse 10.5.3's internal choices** (sparsity format and saxpy/dot method), which may change between versions.
- **The BFS baseline allocates an O(n/64) bitset per query**, and that cost is included in its latencies. This makes the baseline slower at large n, so it favours GraphBLAS (see [the caveat](#caveat-the-bfs-baseline-gets-slower-with-graph-size)).
- **Both engines return `Vec<OutPoint>`**, so result materialisation (index → outpoint) is inside every measured query, for both engines.

## References

- RedisGraph: GraphBLAS Enabled Graph Database: https://arxiv.org/abs/1905.01294
- Burkhardt, Optimal Algebraic Breadth-First Search for Sparse Graphs: https://arxiv.org/abs/1906.03113 (future work, not implemented)
- SuiteSparse:GraphBLAS: https://github.com/DrTimothyAldenDavis/SuiteSparse
- Arkade: https://github.com/arkade-os/arkd
