//! Correctness: hand-checked fixtures on both engines, generator properties, and seeded
//! randomized equivalence between the GraphBLAS engine (bulk-built and incrementally
//! built) and the BFS baseline. Vertices are VTXOs; batch rounds are the origin.

use ark_graph::bfs::BfsStore;
use ark_graph::generator::{self, outputs, tx, Mixed, Rng, Topology};
use ark_graph::grb::GrbStore;
use ark_graph::{BfsGraph, Graph, GrbGraph, InsertError, Kind, Origin, QueryError, Store};
use bitcoin::hashes::Hash;
use bitcoin::{OutPoint, Transaction, Txid};
use std::collections::HashSet;

/// A batch round with `n` genesis VTXOs; `tag` makes its txid unique.
fn round(tag: u8, n: u32) -> Transaction {
    tx(&[OutPoint { txid: Txid::from_byte_array([tag; 32]), vout: 0 }], n)
}

fn op(t: &Transaction, vout: u32) -> OutPoint {
    OutPoint { txid: t.compute_txid(), vout }
}

fn set(r: Result<Vec<OutPoint>, QueryError>) -> Vec<OutPoint> {
    let mut v = r.unwrap();
    v.sort();
    v
}

fn ops(v: &[OutPoint]) -> Vec<OutPoint> {
    let mut v = v.to_vec();
    v.sort();
    v
}

fn origin_sorted(o: Origin) -> Origin {
    let (mut a, mut g, mut r) = (o.ancestry, o.genesis, o.rounds);
    a.sort();
    g.sort();
    r.sort();
    Origin { ancestry: a, genesis: g, rounds: r }
}

fn empty_graph<S: Store>() {
    let g = Graph::<S>::new();
    let x = OutPoint { txid: Txid::from_byte_array([7; 32]), vout: 0 };
    assert_eq!(g.len(), 0);
    assert_eq!(g.ancestors(&x), Err(QueryError::UnknownVtxo(x)));
    assert_eq!(g.descendants(&x), Err(QueryError::UnknownVtxo(x)));
    assert_eq!(g.common_ancestors(&x, &x), Err(QueryError::UnknownVtxo(x)));
    assert_eq!(g.origin(&[x]), Err(QueryError::UnknownVtxo(x)));
    assert_eq!(g.union_ancestors(&[]), Ok(vec![]));
}

fn chain<S: Store>() {
    let r = round(1, 1);
    let a = tx(&[op(&r, 0)], 1);
    let b = tx(&[op(&a, 0)], 1);
    let c = tx(&[op(&b, 0)], 1);
    let mut g = Graph::<S>::new();
    g.insert_batch(&r).unwrap();
    for t in [&a, &b, &c] {
        g.insert_transaction(t).unwrap();
    }
    assert_eq!(g.len(), 4);
    assert_eq!(g.edge_count(), 3);
    assert_eq!(set(g.ancestors(&op(&c, 0))), ops(&[op(&r, 0), op(&a, 0), op(&b, 0)]));
    assert_eq!(set(g.descendants(&op(&r, 0))), ops(&[op(&a, 0), op(&b, 0), op(&c, 0)]));
    assert_eq!(set(g.ancestors(&op(&r, 0))), vec![]);
    let o = origin_sorted(g.origin(&[op(&c, 0)]).unwrap());
    assert_eq!(o.ancestry, ops(&[op(&r, 0), op(&a, 0), op(&b, 0), op(&c, 0)]));
    assert_eq!(o.genesis, vec![op(&r, 0)]);
    assert_eq!(o.rounds, vec![r.compute_txid()]);
    // a genesis VTXO is its own origin
    assert_eq!(g.origin(&[op(&r, 0)]).unwrap().genesis, vec![op(&r, 0)]);
}

/// The VTXO-level case: S splits one genesis VTXO into S:0 (Alice) and S:1 (Bob).
/// Each sibling's descendants and ancestors must not include the other's branch.
fn sibling_outputs<S: Store>() {
    let r = round(1, 1);
    let s = tx(&[op(&r, 0)], 2);
    let alice = tx(&[op(&s, 0)], 1);
    let bob = tx(&[op(&s, 1)], 1);
    let m = tx(&[op(&alice, 0), op(&bob, 0)], 1);
    let mut g = Graph::<S>::new();
    g.insert_batch(&r).unwrap();
    for t in [&s, &alice, &bob] {
        g.insert_transaction(t).unwrap();
    }
    assert_eq!(set(g.descendants(&op(&s, 0))), vec![op(&alice, 0)]);
    assert_eq!(set(g.descendants(&op(&s, 1))), vec![op(&bob, 0)]);
    assert_eq!(set(g.ancestors(&op(&alice, 0))), ops(&[op(&r, 0), op(&s, 0)]));
    assert_eq!(set(g.common_ancestors(&op(&alice, 0), &op(&bob, 0))), vec![op(&r, 0)]);
    g.insert_transaction(&m).unwrap();
    assert_eq!(
        set(g.ancestors(&op(&m, 0))),
        ops(&[op(&r, 0), op(&s, 0), op(&s, 1), op(&alice, 0), op(&bob, 0)])
    );
    assert_eq!(set(g.descendants(&op(&s, 0))), ops(&[op(&alice, 0), op(&m, 0)]));
    // a seed that is an ancestor of another seed is part of the union
    assert_eq!(set(g.union_ancestors(&[op(&s, 0), op(&alice, 0)])), ops(&[op(&r, 0), op(&s, 0)]));
}

/// The user's scenario: a tx spending 10–20 VTXOs from several batch rounds.
fn merge_of_many<S: Store>() {
    let r1 = round(1, 8);
    let r2 = round(2, 8);
    let r3 = round(3, 4); // never spent: must not appear as an origin
    let hops: Vec<Transaction> = (0..8).map(|v| tx(&[op(&r2, v)], 1)).collect();
    let mut inputs: Vec<OutPoint> = (0..8).map(|v| op(&r1, v)).collect(); // 8 genesis VTXOs directly
    inputs.extend(hops.iter().map(|h| op(h, 0))); // 8 VTXOs one hop from round 2
    let merge = tx(&inputs, 2);
    let mut g = Graph::<S>::new();
    for r in [&r1, &r2, &r3] {
        g.insert_batch(r).unwrap();
    }
    for h in &hops {
        g.insert_transaction(h).unwrap();
    }
    // Checking a tx's ancestry before inserting it: its 16 inputs are the query.
    let o = origin_sorted(g.origin(&inputs).unwrap());
    let mut rounds = vec![r1.compute_txid(), r2.compute_txid()];
    rounds.sort();
    assert_eq!(o.rounds, rounds);
    let mut genesis: Vec<OutPoint> = (0..8).map(|v| op(&r1, v)).chain((0..8).map(|v| op(&r2, v))).collect();
    genesis.sort();
    assert_eq!(o.genesis, genesis);
    assert_eq!(o.ancestry.len(), 24);
    g.insert_transaction(&merge).unwrap();
    assert_eq!(g.edge_count(), 8 + 16 * 2);
    assert_eq!(origin_sorted(g.origin(&[op(&merge, 1)]).unwrap()).genesis, genesis);
}

fn disconnected<S: Store>() {
    let r1 = round(1, 1);
    let r2 = round(2, 1);
    let a = tx(&[op(&r1, 0)], 1);
    let b = tx(&[op(&r2, 0)], 1);
    let mut g = Graph::<S>::new();
    g.insert_batch(&r1).unwrap();
    g.insert_batch(&r2).unwrap();
    g.insert_transaction(&a).unwrap();
    g.insert_transaction(&b).unwrap();
    assert_eq!(set(g.common_ancestors(&op(&a, 0), &op(&b, 0))), vec![]);
    assert_eq!(set(g.union_ancestors(&[op(&a, 0), op(&b, 0)])), ops(&[op(&r1, 0), op(&r2, 0)]));
    assert_eq!(g.origin(&[op(&a, 0)]).unwrap().rounds, vec![r1.compute_txid()]);
}

fn invalid_inserts<S: Store>() {
    let r = round(1, 2);
    let a = tx(&[op(&r, 0)], 1);
    let mut g = Graph::<S>::new();
    g.insert_batch(&r).unwrap();
    g.insert_transaction(&a).unwrap();
    let before = (g.len(), g.edge_count());

    assert_eq!(g.insert_batch(&r), Err(InsertError::Duplicate(r.compute_txid())));
    assert_eq!(g.insert_transaction(&a), Err(InsertError::Duplicate(a.compute_txid())));
    let bad_vout = OutPoint { txid: r.compute_txid(), vout: 2 };
    assert_eq!(g.insert_transaction(&tx(&[bad_vout], 1)), Err(InsertError::UnknownVtxo(bad_vout)));
    let unknown = OutPoint { txid: Txid::from_byte_array([42; 32]), vout: 0 };
    assert_eq!(g.insert_transaction(&tx(&[unknown], 1)), Err(InsertError::UnknownVtxo(unknown)));
    assert_eq!(g.insert_transaction(&tx(&[op(&r, 0)], 2)), Err(InsertError::DoubleSpend(op(&r, 0))));
    assert_eq!(g.insert_transaction(&tx(&[op(&r, 1), op(&r, 1)], 1)), Err(InsertError::DoubleSpend(op(&r, 1))));
    let no_in = tx(&[], 1);
    assert_eq!(g.insert_transaction(&no_in), Err(InsertError::NoInputs(no_in.compute_txid())));
    let no_out = tx(&[op(&r, 1)], 0);
    assert_eq!(g.insert_transaction(&no_out), Err(InsertError::NoOutputs(no_out.compute_txid())));
    // valid first input, invalid second: the whole tx is rejected and r:1 stays unspent
    assert_eq!(g.insert_transaction(&tx(&[op(&r, 1), bad_vout], 1)), Err(InsertError::UnknownVtxo(bad_vout)));
    assert_eq!((g.len(), g.edge_count()), before);

    let b = tx(&[op(&r, 1)], 1);
    g.insert_transaction(&b).unwrap();
    assert_eq!(set(g.descendants(&op(&r, 1))), vec![op(&b, 0)]);
}

fn fixtures<S: Store>() {
    empty_graph::<S>();
    chain::<S>();
    sibling_outputs::<S>();
    merge_of_many::<S>();
    disconnected::<S>();
    invalid_inserts::<S>();
}

#[test]
fn fixtures_bfs() {
    fixtures::<BfsStore>();
}

#[test]
fn fixtures_grb() {
    fixtures::<GrbStore>();
}

fn topologies() -> Vec<Topology> {
    vec![
        Topology::Chain,
        Topology::Tree { fanout: 3 },
        Topology::Diamond { width: 4 },
        Topology::Mixed(Mixed::default()),
        Topology::Mixed(Mixed { window: 4, p_merge: 0.6, p_split: 0.6, ..Mixed::default() }),
        Topology::Mixed(Mixed { window: 100_000, p_round: 0.05, checkpoints: true, ..Mixed::default() }),
        Topology::Mixed(generator::merge20()),
    ]
}

#[test]
fn generator_is_deterministic_and_valid() {
    for topo in topologies() {
        let a = generator::generate(&topo, 500, 1);
        let b = generator::generate(&topo, 500, 1);
        let c = generator::generate(&topo, 500, 2);
        assert_eq!(a.len(), 500);
        assert_eq!(a, b, "{topo:?}");
        assert_ne!(a[0], c[0], "seed must change the batch funding: {topo:?}");
        let ark_inputs: Vec<OutPoint> = a
            .iter()
            .filter(|(k, _)| *k == Kind::Ark)
            .flat_map(|(_, t)| t.input.iter().map(|i| i.previous_output))
            .collect();
        assert_eq!(ark_inputs.len(), ark_inputs.iter().collect::<HashSet<_>>().len(), "VTXO spent twice: {topo:?}");
        let created: HashSet<OutPoint> = a.iter().flat_map(|(_, t)| outputs(t)).collect();
        assert!(ark_inputs.iter().all(|o| created.contains(o)), "spends an unknown VTXO: {topo:?}");
        assert!(BfsGraph::from_transactions(&a).unwrap().edge_count() > 0, "no edges: {topo:?}");
    }
    let m = generator::generate(&Topology::Mixed(generator::merge20()), 2000, 1);
    assert!(m.iter().any(|(_, t)| t.input.len() >= 10), "merge20 must contain 10–20 input merges");
}

#[test]
fn randomized_equivalence() {
    const N: usize = 2000;
    for seed in 0..64 {
        for topo in topologies() {
            let txs = generator::generate(&topo, N, seed);
            let bfs = BfsGraph::from_transactions(&txs).unwrap();
            let grb = GrbGraph::from_transactions(&txs).unwrap();
            let mut inc = GrbGraph::new();
            for (kind, t) in &txs {
                inc.insert(*kind, t).unwrap();
            }
            assert_eq!(bfs.edge_count(), grb.edge_count());
            assert_eq!(bfs.edge_count(), inc.edge_count());
            let mut rng = Rng::new(seed ^ 0x5EED);
            let mut pick = || {
                let (_, t) = &txs[rng.below(N as u64) as usize];
                OutPoint { txid: t.compute_txid(), vout: 0 }
            };
            for _ in 0..20 {
                let (a, b) = (pick(), pick());
                let seeds: Vec<OutPoint> = (0..1 + (a.txid.to_byte_array()[0] % 20)).map(|_| pick()).collect();
                let ctx = format!("{topo:?} seed={seed} a={a} b={b}");
                for (name, g) in [("bulk", &grb), ("incremental", &inc)] {
                    assert_eq!(set(g.ancestors(&a)), set(bfs.ancestors(&a)), "ancestors {name} {ctx}");
                    assert_eq!(set(g.descendants(&a)), set(bfs.descendants(&a)), "descendants {name} {ctx}");
                    assert_eq!(
                        set(g.common_ancestors(&a, &b)),
                        set(bfs.common_ancestors(&a, &b)),
                        "common {name} {ctx}"
                    );
                    assert_eq!(set(g.union_ancestors(&seeds)), set(bfs.union_ancestors(&seeds)), "union {name} {ctx}");
                    assert_eq!(
                        origin_sorted(g.origin(&seeds).unwrap()),
                        origin_sorted(bfs.origin(&seeds).unwrap()),
                        "origin {name} {ctx}"
                    );
                }
                // Every ancestry ends at a batch round.
                let o = bfs.origin(&[a]).unwrap();
                assert!(!o.rounds.is_empty() && !o.genesis.is_empty(), "no origin: {ctx}");
            }
        }
    }
}
