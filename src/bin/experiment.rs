//! Experiments Criterion can't express. Appends CSV rows under `$ARK_RESULTS` (default `results/`).
//! `n` is always a number of transactions (batch rounds included). Vertices are VTXOs.
//!
//! experiment env                              GraphBLAS version and thread count
//! experiment build <preset> <n> <bfs|grb> <threads>
//!     one row of build.csv: construction, insertion, settle, interleaved origin-check+insert, memory.
//!     Run one process per row so the RSS numbers are clean.
//! experiment sweep [n]
//!     queries.csv: latency against depth (window), merge frequency, merge size, union and
//!     origin frontier width, and GraphBLAS threads. Each row is labelled with its BFS
//!     profile (levels, max frontier).

use ark_graph::bfs::{profile, BfsStore, Profile};
use ark_graph::generator::{self, Mixed, Rng, Topology};
use ark_graph::{grb, BfsGraph, Dir, Graph, GrbGraph, Kind, Store, VtxoIndex};
use bitcoin::{OutPoint, Transaction};
use std::fs::{File, OpenOptions};
use std::hint::black_box;
use std::io::Write;
use std::time::{Duration, Instant};

fn csv(name: &str, header: &str) -> File {
    let dir = std::env::var("ARK_RESULTS").unwrap_or_else(|_| "results".into());
    std::fs::create_dir_all(&dir).unwrap();
    let path = format!("{dir}/{name}");
    let mut f = OpenOptions::new().create(true).append(true).open(&path).unwrap();
    if f.metadata().unwrap().len() == 0 {
        writeln!(f, "{header}").unwrap();
    }
    f
}

fn rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = s.lines().find(|l| l.starts_with("VmRSS:")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn ns(d: Duration) -> u128 {
    d.as_nanos()
}

const BUILD_REPS: usize = 5;

fn median(mut v: Vec<u128>) -> u128 {
    v.sort_unstable();
    v[v.len() / 2]
}

fn build<S: Store>(preset: &str, n: usize, engine: &str, threads: i32) {
    let txs = generator::generate(&generator::preset(preset).expect("unknown preset"), n, 1);
    // Memory: the first build in a fresh process, before anything else is allocated.
    let rss0 = rss_kb();
    let mut g = Graph::<S>::from_transactions(&txs).unwrap();
    g.settle();
    let rss_kb = rss_kb() - rss0;
    let (vtxos, rounds, edges) = (g.len(), g.index().rounds(), g.edge_count());
    let (store_bytes, index_bytes) = (g.store().bytes(), g.index().bytes());
    drop(g);

    let m = (n / 10).clamp(1, 10_000);
    let k_max = (n / 10).clamp(1, 1_000);
    let (mut index, mut build, mut insert, mut settle, mut inter, mut ks) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    for _ in 0..BUILD_REPS {
        // The shared VTXO index alone (txid hashing, mapping, validation): the same cost for both engines.
        let t = Instant::now();
        let mut idx = VtxoIndex::default();
        for (kind, tx) in &txs {
            idx.admit(*kind, tx).unwrap();
        }
        index.push(ns(t.elapsed()));
        drop(idx);

        let t = Instant::now();
        let mut g = Graph::<S>::from_transactions(&txs).unwrap();
        g.settle();
        build.push(ns(t.elapsed()));
        drop(g);

        // Incremental insertion of m txs into a graph that already holds n - m.
        let mut g = Graph::<S>::from_transactions(&txs[..n - m]).unwrap();
        let t = Instant::now();
        for (kind, tx) in &txs[n - m..] {
            g.insert(*kind, tx).unwrap();
        }
        insert.push(ns(t.elapsed()) / m as u128);
        let t = Instant::now();
        g.settle();
        settle.push(ns(t.elapsed()));
        drop(g);

        // Interleaved: check each incoming Ark tx's origin (the ancestry of its inputs back
        // to batch rounds), then insert it. GraphBLAS assembles pending tuples on every
        // query. Stops early after 2 s, because a deep chain makes each query traverse ~n levels.
        let mut g = Graph::<S>::from_transactions(&txs[..n - k_max]).unwrap();
        let t = Instant::now();
        let mut k = 0;
        for (kind, tx) in &txs[n - k_max..] {
            if *kind == Kind::Ark {
                let inputs: Vec<OutPoint> = tx.input.iter().map(|i| i.previous_output).collect();
                black_box(g.origin(&inputs).unwrap());
            }
            g.insert(*kind, tx).unwrap();
            k += 1;
            if t.elapsed() > Duration::from_secs(2) {
                break;
            }
        }
        inter.push(ns(t.elapsed()) / k as u128);
        ks.push(k as u128);
    }

    let mut f = csv(
        "build.csv",
        "engine,threads,topology,n,vtxos,rounds,edges,reps,index_ns,build_ns,insert_m,insert_ns_per_tx,settle_ns,interleaved_k,interleaved_ns_per_tx,store_bytes,index_bytes,rss_build_kb",
    );
    writeln!(
        f,
        "{engine},{threads},{preset},{n},{vtxos},{rounds},{edges},{BUILD_REPS},{},{},{m},{},{},{},{},{store_bytes},{index_bytes},{rss_kb}",
        median(index),
        median(build),
        median(insert),
        median(settle),
        median(ks),
        median(inter)
    )
    .unwrap();
}

/// One warm-up, then at least 5 reps and at least 20 ms. Returns (median, p10, p90, reps).
fn time(mut f: impl FnMut() -> usize) -> (u128, u128, u128, usize) {
    black_box(f());
    let mut v = Vec::new();
    let start = Instant::now();
    while v.len() < 5 || start.elapsed() < Duration::from_millis(20) {
        let t = Instant::now();
        black_box(f());
        v.push(ns(t.elapsed()));
    }
    v.sort_unstable();
    (v[v.len() / 2], v[v.len() / 10], v[v.len() * 9 / 10], v.len())
}

enum Query {
    Ancestors(OutPoint),
    Descendants(OutPoint),
    Common(OutPoint, OutPoint),
    Union(Vec<OutPoint>),
    /// Ancestry of a would-be tx's inputs back to their batch rounds.
    Origin(Vec<OutPoint>),
}

impl Query {
    fn name(&self) -> &'static str {
        match self {
            Query::Ancestors(_) => "ancestors",
            Query::Descendants(_) => "descendants",
            Query::Common(..) => "common",
            Query::Union(_) => "union",
            Query::Origin(_) => "origin",
        }
    }

    fn run<S: Store>(&self, g: &Graph<S>) -> usize {
        match self {
            Query::Ancestors(a) => g.ancestors(a),
            Query::Descendants(a) => g.descendants(a),
            Query::Common(a, b) => g.common_ancestors(a, b),
            Query::Union(s) => g.union_ancestors(s),
            Query::Origin(s) => g.origin(s).map(|o| o.ancestry),
        }
        .unwrap()
        .len()
    }

    /// BFS profile of the query, plus the Jaccard overlap of the two ancestor sets for `Common`.
    fn label(&self, bfs: &BfsGraph) -> (usize, Profile, f64) {
        let idx = |v: &OutPoint| bfs.index().get(v).unwrap();
        let p = |seeds: &[u32], dir| profile(bfs.store(), seeds, dir);
        match self {
            Query::Ancestors(a) => (1, p(&[idx(a)], Dir::Up), f64::NAN),
            Query::Descendants(a) => (1, p(&[idx(a)], Dir::Down), f64::NAN),
            Query::Union(s) | Query::Origin(s) => {
                (s.len(), p(&s.iter().map(idx).collect::<Vec<_>>(), Dir::Up), f64::NAN)
            }
            Query::Common(a, b) => {
                let (pa, pb) = (p(&[idx(a)], Dir::Up), p(&[idx(b)], Dir::Up));
                let both = self.run(bfs);
                let either = pa.size + pb.size - both;
                let jaccard = if either == 0 { 0.0 } else { both as f64 / either as f64 };
                let prof = Profile {
                    levels: pa.levels.max(pb.levels),
                    max_frontier: pa.max_frontier.max(pb.max_frontier),
                    size: both,
                };
                (2, prof, jaccard)
            }
        }
    }
}

/// Output 0 of a random tx among the last `within`.
fn pick(rng: &mut Rng, txs: &[(Kind, Transaction)], within: usize) -> OutPoint {
    let (_, t) = &txs[txs.len() - 1 - rng.below(within as u64) as usize];
    OutPoint { txid: t.compute_txid(), vout: 0 }
}

/// `k` distinct random VTXOs among the outputs of the last `within` txs, as a new tx would spend.
fn pick_many(rng: &mut Rng, txs: &[(Kind, Transaction)], within: usize, k: usize) -> Vec<OutPoint> {
    let mut v: Vec<OutPoint> = Vec::with_capacity(k);
    while v.len() < k {
        let (_, t) = &txs[txs.len() - 1 - rng.below(within as u64) as usize];
        let o = OutPoint { txid: t.compute_txid(), vout: rng.below(t.output.len() as u64) as u32 };
        if !v.contains(&o) {
            v.push(o);
        }
    }
    v
}

fn sweep(n: usize) {
    let threads: Vec<i32> = std::env::var("ARK_GRB_THREADS")
        .unwrap_or_else(|_| "1,2,4".into())
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();
    let mut graphs: Vec<(String, Topology)> = ["chain", "tree4", "diamond8"]
        .into_iter()
        .map(|p| (format!("{p},"), generator::preset(p).unwrap()))
        .collect();
    for w in [1, 8, 64, 1024, n] {
        graphs.push((format!("depth,window={w}"), Topology::Mixed(Mixed { window: w, ..Mixed::default() })));
    }
    for pm in [0.0, 0.1, 0.3, 0.6] {
        graphs.push((format!("merge,p_merge={pm}"), Topology::Mixed(Mixed { p_merge: pm, ..Mixed::default() })));
    }
    for (lo, hi) in [(2, 4), (5, 10), (10, 20)] {
        let m = Mixed { merge_in: (lo, hi), ..generator::merge20() };
        graphs.push((format!("merge_size,merge_in={lo}-{hi}"), Topology::Mixed(m)));
    }
    graphs.push(("checkpoints,".into(), generator::preset("mixed-cp").unwrap()));

    let mut f = csv(
        "queries.csv",
        "sweep,param,n,vtxos,edges,engine,threads,op,seeds,levels,max_frontier,result,jaccard,median_ns,p10_ns,p90_ns,reps",
    );
    for (label, topo) in graphs {
        let txs = generator::generate(&topo, n, 1);
        let bfs = BfsGraph::from_transactions(&txs).unwrap();
        let grb = GrbGraph::from_transactions(&txs).unwrap();
        let mut rng = Rng::new(11);
        let mut queries = Vec::new();
        for i in 0..50 {
            queries.push(Query::Ancestors(pick(&mut rng, &txs, n)));
            queries.push(Query::Descendants(pick(&mut rng, &txs, n)));
            // Half the pairs are two of the last 64 txs, which tend to share ancestry; the rest are random.
            let within = if i % 2 == 0 { n.min(64) } else { n };
            let b = pick(&mut rng, &txs, within);
            queries.push(Query::Common(pick(&mut rng, &txs, within), b));
        }
        for k in [1, 10, 100, 1000] {
            for _ in 0..10 {
                queries.push(Query::Union((0..k).map(|_| pick(&mut rng, &txs, n)).collect()));
            }
        }
        // A new tx spending 10 or 20 recent VTXOs: check its ancestry back to the batch rounds.
        for k in [10, 20] {
            for _ in 0..20 {
                queries.push(Query::Origin(pick_many(&mut rng, &txs, n.min(1000), k)));
            }
        }
        eprintln!("sweep {label} n={n}: {} vtxos, {} queries", bfs.len(), queries.len());
        for q in &queries {
            let (seeds, prof, jac) = q.label(&bfs);
            let mut row = |engine: &str, th: i32, (med, p10, p90, reps): (u128, u128, u128, usize)| {
                writeln!(
                    f,
                    "{label},{n},{},{},{engine},{th},{},{seeds},{},{},{},{jac},{med},{p10},{p90},{reps}",
                    bfs.len(),
                    bfs.edge_count(),
                    q.name(),
                    prof.levels,
                    prof.max_frontier,
                    prof.size
                )
                .unwrap();
            };
            row("bfs", 1, time(|| q.run(&bfs)));
            for &th in &threads {
                grb::set_threads(th);
                row("grb", th, time(|| q.run(&grb)));
            }
            grb::set_threads(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(String::as_str);
    match arg(0) {
        Some("env") => {
            let (a, b, c) = grb::version();
            println!("graphblas {a}.{b}.{c}\ngrb_threads_default {}", grb::threads());
        }
        Some("build") => {
            let preset = arg(1).expect("preset");
            let n: usize = arg(2).expect("n").parse().unwrap();
            let threads: i32 = arg(4).unwrap_or("1").parse().unwrap();
            grb::set_threads(threads);
            match arg(3) {
                Some("bfs") => build::<BfsStore>(preset, n, "bfs", 1),
                Some("grb") => build::<ark_graph::grb::GrbStore>(preset, n, "grb", threads),
                e => panic!("engine must be bfs or grb, got {e:?}"),
            }
        }
        Some("sweep") => sweep(arg(1).map_or(100_000, |s| s.parse().unwrap())),
        _ => {
            eprintln!("usage: experiment env | build <preset> <n> <bfs|grb> <threads> | sweep [n]");
            eprintln!("presets: {}", generator::PRESETS.join(" "));
            std::process::exit(2);
        }
    }
}
