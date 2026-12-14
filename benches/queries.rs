//! Criterion query latency: preset topology × size (transactions) × operation × engine.
//! Vertices are VTXOs.
//! `ARK_MAX_N` caps the size (default 100000; set 1000000 for the full grid).
//! `ARK_BENCH_THREADS` lists GraphBLAS thread counts (default "1"); BFS always runs single-threaded.
//! IDs are `{topo}/{n}` / `{op}/{engine}` / `t{threads}`, and the CSV export (raw.csv) has the same columns.

use ark_graph::generator::{self, Rng, PRESETS};
use ark_graph::{grb, BfsGraph, Graph, GrbGraph, Kind, Store};
use bitcoin::{OutPoint, Transaction};
use criterion::{criterion_group, criterion_main, BenchmarkGroup, BenchmarkId, Criterion, SamplingMode};
use std::hint::black_box;
use std::time::Duration;

fn env_list(key: &str, default: &str) -> Vec<usize> {
    std::env::var(key).unwrap_or_else(|_| default.into()).split(',').map(|s| s.trim().parse().unwrap()).collect()
}

struct Targets {
    deep: OutPoint,
    mid: OutPoint,
    root: OutPoint,
    pair: (OutPoint, OutPoint),
    seeds: Vec<OutPoint>,
    merge_inputs: Vec<OutPoint>,
}

fn targets(txs: &[(Kind, Transaction)]) -> Targets {
    let vtxo = |i: usize| OutPoint { txid: txs[i].1.compute_txid(), vout: 0 };
    let n = txs.len();
    let mut rng = Rng::new(7);
    // The newest tx that spends at least 10 VTXOs; without one, a tx spending the 16 newest VTXOs.
    let merge_inputs = match txs.iter().rev().find(|(k, t)| *k == Kind::Ark && t.input.len() >= 10) {
        Some((_, t)) => t.input.iter().map(|i| i.previous_output).collect(),
        None => (n - 16..n).map(vtxo).collect(),
    };
    Targets {
        deep: vtxo(n - 1),
        mid: vtxo(n / 2),
        root: vtxo(0),
        pair: (vtxo(n - 1), vtxo(n - 2)),
        seeds: (0..100).map(|_| vtxo(rng.below(n as u64) as usize)).collect(),
        merge_inputs,
    }
}

fn ops<S: Store>(
    group: &mut BenchmarkGroup<criterion::measurement::WallTime>,
    engine: &str,
    threads: usize,
    g: &Graph<S>,
    t: &Targets,
) {
    let id = |op: &str| BenchmarkId::new(format!("{op}/{engine}"), format!("t{threads}"));
    group.bench_function(id("ancestors_deep"), |b| b.iter(|| black_box(g.ancestors(&t.deep).unwrap())));
    group.bench_function(id("ancestors_mid"), |b| b.iter(|| black_box(g.ancestors(&t.mid).unwrap())));
    group.bench_function(id("descendants_root"), |b| b.iter(|| black_box(g.descendants(&t.root).unwrap())));
    group.bench_function(id("descendants_mid"), |b| b.iter(|| black_box(g.descendants(&t.mid).unwrap())));
    group.bench_function(id("common"), |b| b.iter(|| black_box(g.common_ancestors(&t.pair.0, &t.pair.1).unwrap())));
    group.bench_function(id("union100"), |b| b.iter(|| black_box(g.union_ancestors(&t.seeds).unwrap())));
    group.bench_function(id("origin_merge"), |b| b.iter(|| black_box(g.origin(&t.merge_inputs).unwrap())));
}

fn queries(c: &mut Criterion) {
    let max_n = env_list("ARK_MAX_N", "100000")[0];
    let threads = env_list("ARK_BENCH_THREADS", "1");
    for name in PRESETS {
        for n in [1_000, 10_000, 100_000, 1_000_000].into_iter().filter(|&n| n <= max_n) {
            let txs = generator::generate(&generator::preset(name).unwrap(), n, 1);
            let t = targets(&txs);
            let bfs = BfsGraph::from_transactions(&txs).unwrap();
            let grb = GrbGraph::from_transactions(&txs).unwrap();
            let mut group = c.benchmark_group(format!("{name}/{n}"));
            group.warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(3));
            if n >= 100_000 {
                // Flat: the same iteration count per sample. Deep-chain queries take seconds each at 1M.
                group.sample_size(10).sampling_mode(SamplingMode::Flat);
            }
            ops(&mut group, "bfs", 1, &bfs, &t);
            for &th in &threads {
                grb::set_threads(th as i32);
                assert_eq!(grb::threads(), th as i32);
                ops(&mut group, "grb", th, &grb, &t);
            }
            grb::set_threads(1);
            group.finish();
        }
    }
}

criterion_group!(benches, queries);
criterion_main!(benches);
