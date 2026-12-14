//! Arkade VTXO graph. **Vertices are VTXOs** (outpoints) and **edges are transactions**:
//! an Ark transaction spending VTXOs `I` and creating VTXOs `O` adds an edge `i → o`
//! for every `i ∈ I`, `o ∈ O`. Batch rounds create the genesis VTXOs, which have no
//! parents. Every other transaction must spend known VTXOs, so by construction every
//! ancestry ends at a batch round.
//!
//! Two interchangeable adjacency stores: SuiteSparse:GraphBLAS sparse matrices
//! ([`grb::GrbStore`]) and adjacency-list BFS ([`bfs::BfsStore`]). VTXO mapping and
//! validation live in one shared [`VtxoIndex`], so the engines differ only in storage
//! and traversal.

pub mod bfs;
pub mod generator;
pub mod grb;

use bitcoin::{OutPoint, Transaction, Txid};
use std::collections::HashMap;
use std::mem::size_of;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Batch round (commitment tx): its outputs are genesis VTXOs. Inputs are on-chain and not tracked.
    Batch,
    /// Offchain Ark tx (including checkpoint txs): spends known VTXOs and creates new ones.
    Ark,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InsertError {
    Duplicate(Txid),
    /// The tx creates no VTXO.
    NoOutputs(Txid),
    /// Ark tx that spends nothing. Only batch rounds may create VTXOs from nothing.
    NoInputs(Txid),
    /// Ark tx input that is not a VTXO in the graph. This includes a bad vout on a known tx.
    UnknownVtxo(OutPoint),
    /// VTXO already spent, by an earlier tx or earlier in this one.
    DoubleSpend(OutPoint),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryError {
    UnknownVtxo(OutPoint),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// Towards parents (ancestors).
    Up,
    /// Towards children (descendants).
    Down,
}

/// What a set of VTXOs (for example a tx's inputs) descends from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// The queried VTXOs plus all their ancestors.
    pub ancestry: Vec<OutPoint>,
    /// Members of `ancestry` that are genesis VTXOs.
    pub genesis: Vec<OutPoint>,
    /// Batch round txids those genesis VTXOs came from, deduplicated.
    pub rounds: Vec<Txid>,
}

const NO_ROUND: u32 = u32::MAX;

/// Dense VTXO <-> index mapping, the batch round of each genesis VTXO, and spent flags.
#[derive(Default)]
pub struct VtxoIndex {
    ids: HashMap<OutPoint, u32>,
    vtxos: Vec<OutPoint>,
    /// Per VTXO: index into `rounds` if it is genesis, else `NO_ROUND`.
    round: Vec<u32>,
    spent: Vec<bool>,
    rounds: Vec<Txid>,
}

impl VtxoIndex {
    /// Validates `tx` and registers it only if valid. Returns its input VTXOs and the
    /// index range of the VTXOs it creates.
    pub fn admit(&mut self, kind: Kind, tx: &Transaction) -> Result<(Vec<u32>, Range<u32>), InsertError> {
        let txid = tx.compute_txid();
        if tx.output.is_empty() {
            return Err(InsertError::NoOutputs(txid));
        }
        // Every tx here has outputs, so `txid:0` exists iff the tx was already inserted.
        if self.ids.contains_key(&OutPoint { txid, vout: 0 }) {
            return Err(InsertError::Duplicate(txid));
        }
        let mut inputs = Vec::new();
        if kind == Kind::Ark {
            if tx.input.is_empty() {
                return Err(InsertError::NoInputs(txid));
            }
            inputs.reserve(tx.input.len());
            for (k, input) in tx.input.iter().enumerate() {
                let op = input.previous_output;
                let v = *self.ids.get(&op).ok_or(InsertError::UnknownVtxo(op))?;
                // ponytail: O(k^2) same-tx duplicate check, fine for the ~20 inputs a tx has
                if self.spent[v as usize] || tx.input[..k].iter().any(|i| i.previous_output == op) {
                    return Err(InsertError::DoubleSpend(op));
                }
                inputs.push(v);
            }
        }
        for &v in &inputs {
            self.spent[v as usize] = true;
        }
        let round = match kind {
            Kind::Batch => {
                self.rounds.push(txid);
                (self.rounds.len() - 1) as u32
            }
            Kind::Ark => NO_ROUND,
        };
        let first = self.vtxos.len() as u32;
        for vout in 0..tx.output.len() as u32 {
            let op = OutPoint { txid, vout };
            self.ids.insert(op, first + vout);
            self.vtxos.push(op);
            self.round.push(round);
            self.spent.push(false);
        }
        Ok((inputs, first..first + tx.output.len() as u32))
    }

    pub fn get(&self, vtxo: &OutPoint) -> Option<u32> {
        self.ids.get(vtxo).copied()
    }

    pub fn vtxo(&self, idx: u32) -> OutPoint {
        self.vtxos[idx as usize]
    }

    /// Batch round txid, if `idx` is a genesis VTXO.
    pub fn round_of(&self, idx: u32) -> Option<Txid> {
        let r = self.round[idx as usize];
        (r != NO_ROUND).then(|| self.rounds[r as usize])
    }

    /// Number of VTXOs.
    pub fn len(&self) -> usize {
        self.vtxos.len()
    }

    pub fn is_empty(&self) -> bool {
        self.vtxos.is_empty()
    }

    pub fn rounds(&self) -> usize {
        self.rounds.len()
    }

    /// Approximate heap bytes (hashbrown: one control byte per bucket).
    pub fn bytes(&self) -> usize {
        self.ids.capacity() * (size_of::<(OutPoint, u32)>() + 1)
            + self.vtxos.capacity() * size_of::<OutPoint>()
            + self.round.capacity() * size_of::<u32>()
            + self.spent.capacity()
            + self.rounds.capacity() * size_of::<Txid>()
    }
}

/// The only part that differs between engines: adjacency storage and traversal.
pub trait Store: Default {
    type Set;
    /// Appends vertex `n` (the next index) with in-edges from `parents`.
    fn push(&mut self, parents: &[u32]);
    /// Builds an empty store into `n` vertices with `(parent, child)` edges.
    fn bulk(&mut self, n: u32, edges: &[(u32, u32)]);
    /// Every vertex reachable from `seeds` through at least one edge.
    fn reach(&self, seeds: &[u32], dir: Dir) -> Self::Set;
    /// Boolean intersection.
    fn and(&self, a: &Self::Set, b: &Self::Set) -> Self::Set;
    /// Members in no particular order.
    fn members(&self, s: &Self::Set) -> Vec<u32>;
    /// Finishes any deferred work (GraphBLAS pending tuples).
    fn settle(&mut self) {}
    fn bytes(&self) -> usize;
}

#[derive(Default)]
pub struct Graph<S: Store> {
    index: VtxoIndex,
    store: S,
    edges: usize,
}

pub type GrbGraph = Graph<grb::GrbStore>;
pub type BfsGraph = Graph<bfs::BfsStore>;

impl<S: Store> Graph<S> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bulk construction. Transactions must be in topological order (parents first).
    pub fn from_transactions(txs: &[(Kind, Transaction)]) -> Result<Self, InsertError> {
        let mut g = Self::new();
        let mut edges = Vec::with_capacity(txs.len() * 2);
        for (kind, tx) in txs {
            let (inputs, outputs) = g.index.admit(*kind, tx)?;
            for o in outputs {
                edges.extend(inputs.iter().map(|&i| (i, o)));
            }
        }
        g.store.bulk(g.index.len() as u32, &edges);
        g.edges = edges.len();
        Ok(g)
    }

    pub fn insert(&mut self, kind: Kind, tx: &Transaction) -> Result<(), InsertError> {
        let (inputs, outputs) = self.index.admit(kind, tx)?;
        self.edges += inputs.len() * outputs.len();
        for _ in outputs {
            self.store.push(&inputs); // every new VTXO gets an in-edge from every input
        }
        Ok(())
    }

    /// A batch round: its outputs become genesis VTXOs.
    pub fn insert_batch(&mut self, tx: &Transaction) -> Result<(), InsertError> {
        self.insert(Kind::Batch, tx)
    }

    /// An offchain Ark tx: every input must be a known, unspent VTXO.
    pub fn insert_transaction(&mut self, tx: &Transaction) -> Result<(), InsertError> {
        self.insert(Kind::Ark, tx)
    }

    pub fn ancestors(&self, vtxo: &OutPoint) -> Result<Vec<OutPoint>, QueryError> {
        self.reach(std::slice::from_ref(vtxo), Dir::Up)
    }

    /// VTXOs derived from `vtxo`. These come only from the tx that spent this VTXO, not from its siblings.
    pub fn descendants(&self, vtxo: &OutPoint) -> Result<Vec<OutPoint>, QueryError> {
        self.reach(std::slice::from_ref(vtxo), Dir::Down)
    }

    /// Union of the ancestor sets, from one multi-seed frontier. A seed that is an
    /// ancestor of another seed is included.
    pub fn union_ancestors(&self, vtxos: &[OutPoint]) -> Result<Vec<OutPoint>, QueryError> {
        self.reach(vtxos, Dir::Up)
    }

    /// Boolean intersection of the two ancestor sets.
    pub fn common_ancestors(&self, a: &OutPoint, b: &OutPoint) -> Result<Vec<OutPoint>, QueryError> {
        let (ia, ib) = (self.idx(a)?, self.idx(b)?);
        let sa = self.store.reach(&[ia], Dir::Up);
        let sb = self.store.reach(&[ib], Dir::Up);
        Ok(self.vtxos(&self.store.and(&sa, &sb)))
    }

    /// Ancestry of `vtxos` (for example a tx's inputs) back to its batch rounds. The
    /// traversal is the store's; the genesis lookup is a pass over the result that both
    /// engines share.
    pub fn origin(&self, vtxos: &[OutPoint]) -> Result<Origin, QueryError> {
        let mut seeds = vtxos.iter().map(|v| self.idx(v)).collect::<Result<Vec<_>, _>>()?;
        seeds.sort_unstable();
        seeds.dedup();
        let mut ancestry = if seeds.is_empty() { vec![] } else { self.store.members(&self.store.reach(&seeds, Dir::Up)) };
        ancestry.retain(|v| seeds.binary_search(v).is_err());
        ancestry.extend_from_slice(&seeds);
        let genesis: Vec<u32> = ancestry.iter().copied().filter(|&v| self.index.round_of(v).is_some()).collect();
        let mut rounds: Vec<Txid> = genesis.iter().filter_map(|&v| self.index.round_of(v)).collect();
        rounds.sort_unstable();
        rounds.dedup();
        Ok(Origin {
            ancestry: ancestry.into_iter().map(|v| self.index.vtxo(v)).collect(),
            genesis: genesis.into_iter().map(|v| self.index.vtxo(v)).collect(),
            rounds,
        })
    }

    pub fn settle(&mut self) {
        self.store.settle()
    }

    /// Number of VTXOs (vertices).
    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// VTXO → VTXO edges: sum over txs of inputs × outputs.
    pub fn edge_count(&self) -> usize {
        self.edges
    }

    pub fn index(&self) -> &VtxoIndex {
        &self.index
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    fn idx(&self, vtxo: &OutPoint) -> Result<u32, QueryError> {
        self.index.get(vtxo).ok_or(QueryError::UnknownVtxo(*vtxo))
    }

    fn reach(&self, vtxos: &[OutPoint], dir: Dir) -> Result<Vec<OutPoint>, QueryError> {
        let seeds = vtxos.iter().map(|v| self.idx(v)).collect::<Result<Vec<_>, _>>()?;
        if seeds.is_empty() {
            return Ok(vec![]);
        }
        Ok(self.vtxos(&self.store.reach(&seeds, dir)))
    }

    fn vtxos(&self, set: &S::Set) -> Vec<OutPoint> {
        self.store.members(set).into_iter().map(|i| self.index.vtxo(i)).collect()
    }
}
