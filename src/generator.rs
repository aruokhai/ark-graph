//! Deterministic synthetic Arkade histories: batch rounds that create genesis VTXOs,
//! and Ark txs that spend VTXOs and create new ones. Output is in topological order
//! (parents first), and no VTXO is spent twice. Every Ark tx spends only VTXOs created
//! earlier, so every ancestry ends at a batch round.

use crate::Kind;
use bitcoin::hashes::Hash;
use bitcoin::{
    absolute::LockTime, transaction::Version, Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut,
    Txid, Witness,
};
use std::collections::VecDeque;

/// splitmix64: tiny, seedable and stable across crate versions.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n`. ponytail: modulo bias, negligible for the small n used here
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    /// Uniform in `lo..=hi`.
    pub fn range(&mut self, (lo, hi): (u32, u32)) -> u32 {
        lo + self.below((hi - lo + 1) as u64) as u32
    }

    pub fn chance(&mut self, p: f64) -> bool {
        ((self.next_u64() >> 11) as f64) < p * (1u64 << 53) as f64
    }
}

#[derive(Clone, Debug)]
pub enum Topology {
    /// One batch round with 1 VTXO, then each tx spends the previous VTXO and creates 1.
    Chain,
    /// One batch round with 1 VTXO, then each tx spends the oldest unspent VTXO and creates `fanout`.
    Tree { fanout: u32 },
    /// Split 1 VTXO into `width`, spend each 1-in/1-out, merge all `width` into 1, repeat.
    Diamond { width: u32 },
    Mixed(Mixed),
}

/// Batch rounds plus random splits and merges over a pool of unspent VTXOs.
#[derive(Clone, Debug)]
pub struct Mixed {
    /// Genesis VTXOs per batch round.
    pub round_size: u32,
    /// Chance that a step is a new batch round. A round also starts whenever no VTXO is unspent.
    pub p_round: f64,
    /// Inputs per merge, inclusive.
    pub merge_in: (u32, u32),
    pub p_merge: f64,
    /// Outputs per split, inclusive.
    pub split_out: (u32, u32),
    pub p_split: f64,
    /// Inputs are picked from the newest `window` unspent VTXOs: small gives deep histories, large gives shallow, wide ones.
    pub window: usize,
    /// Put a 1-in/1-out checkpoint tx in front of every input (VTXO <- Ark tx <- checkpoint <- prior VTXO).
    pub checkpoints: bool,
}

impl Default for Mixed {
    fn default() -> Self {
        Mixed {
            round_size: 64,
            p_round: 0.01,
            merge_in: (2, 4),
            p_merge: 0.3,
            split_out: (2, 4),
            p_split: 0.3,
            window: 64,
            checkpoints: false,
        }
    }
}

/// A synthetic tx: no scripts or signatures, 1000 sat per output.
pub fn tx(inputs: &[OutPoint], n_out: u32) -> Transaction {
    Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: inputs
            .iter()
            .map(|&previous_output| TxIn {
                previous_output,
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            })
            .collect(),
        output: (0..n_out).map(|_| TxOut { value: Amount::from_sat(1000), script_pubkey: ScriptBuf::new() }).collect(),
    }
}

pub fn outputs(t: &Transaction) -> impl Iterator<Item = OutPoint> {
    let txid = t.compute_txid();
    (0..t.output.len() as u32).map(move |vout| OutPoint { txid, vout })
}

/// A batch round funded by a random on-chain outpoint, creating `n` genesis VTXOs.
pub fn batch(rng: &mut Rng, n: u32) -> Transaction {
    let mut b = [0u8; 32];
    for chunk in b.chunks_mut(8) {
        chunk.copy_from_slice(&rng.next_u64().to_le_bytes());
    }
    tx(&[OutPoint { txid: Txid::from_byte_array(b), vout: 0 }], n)
}

/// Generates exactly `n` transactions (batch rounds included).
pub fn generate(topo: &Topology, n: usize, seed: u64) -> Vec<(Kind, Transaction)> {
    let mut rng = Rng::new(seed);
    let mut txs: Vec<(Kind, Transaction)> = Vec::with_capacity(n);
    let first = batch(&mut rng, 1);
    let genesis = OutPoint { txid: first.compute_txid(), vout: 0 };
    txs.push((Kind::Batch, first));
    match topo {
        Topology::Chain => {
            let mut prev = genesis;
            while txs.len() < n {
                let t = tx(&[prev], 1);
                prev = OutPoint { txid: t.compute_txid(), vout: 0 };
                txs.push((Kind::Ark, t));
            }
        }
        Topology::Tree { fanout } => {
            let mut queue = VecDeque::from([genesis]);
            while txs.len() < n {
                let t = match queue.pop_front() {
                    Some(input) => (Kind::Ark, tx(&[input], *fanout)),
                    None => (Kind::Batch, batch(&mut rng, 1)),
                };
                queue.extend(outputs(&t.1));
                txs.push(t);
            }
        }
        Topology::Diamond { width } => {
            let mut cur = genesis;
            'outer: loop {
                let split = tx(&[cur], *width);
                let mids: Vec<Transaction> = outputs(&split).map(|o| tx(&[o], 1)).collect();
                for t in std::iter::once(split).chain(mids.iter().cloned()) {
                    if txs.len() == n {
                        break 'outer;
                    }
                    txs.push((Kind::Ark, t));
                }
                if txs.len() == n {
                    break;
                }
                let ins: Vec<OutPoint> = mids.iter().flat_map(outputs).collect();
                let merge = tx(&ins, 1);
                cur = OutPoint { txid: merge.compute_txid(), vout: 0 };
                txs.push((Kind::Ark, merge));
            }
        }
        Topology::Mixed(m) => {
            let mut pool: Vec<OutPoint> = vec![genesis];
            while txs.len() < n {
                if pool.is_empty() || rng.chance(m.p_round) {
                    let b = batch(&mut rng, m.round_size);
                    pool.extend(outputs(&b));
                    txs.push((Kind::Batch, b));
                    continue;
                }
                let k = if rng.chance(m.p_merge) { rng.range(m.merge_in) } else { 1 };
                let mut inputs: Vec<OutPoint> = (0..(k as usize).min(pool.len()))
                    .map(|_| {
                        let w = m.window.clamp(1, pool.len()) as u64;
                        let i = pool.len() - 1 - rng.below(w) as usize;
                        pool.swap_remove(i)
                    })
                    .collect();
                if m.checkpoints {
                    for input in inputs.iter_mut() {
                        if txs.len() == n {
                            return txs;
                        }
                        let cp = tx(&[*input], 1);
                        *input = OutPoint { txid: cp.compute_txid(), vout: 0 };
                        txs.push((Kind::Ark, cp));
                    }
                    if txs.len() == n {
                        return txs;
                    }
                }
                let n_out = if rng.chance(m.p_split) { rng.range(m.split_out) } else { 1 };
                let t = tx(&inputs, n_out);
                pool.extend(outputs(&t));
                txs.push((Kind::Ark, t));
            }
        }
    }
    txs
}

/// Named topologies shared by the Criterion bench and the experiment runner.
pub const PRESETS: [&str; 6] = ["chain", "tree4", "diamond8", "mixed", "mixed-cp", "merge20"];

pub fn preset(name: &str) -> Option<Topology> {
    Some(match name {
        "chain" => Topology::Chain,
        "tree4" => Topology::Tree { fanout: 4 },
        "diamond8" => Topology::Diamond { width: 8 },
        "mixed" => Topology::Mixed(Mixed::default()),
        "mixed-cp" => Topology::Mixed(Mixed { checkpoints: true, ..Mixed::default() }),
        // The user's scenario: 1 in 10 Ark txs merges 10–20 VTXOs; batch rounds of 128.
        "merge20" => Topology::Mixed(merge20()),
        _ => return None,
    })
}

pub fn merge20() -> Mixed {
    Mixed { round_size: 128, merge_in: (10, 20), p_merge: 0.1, p_split: 0.5, ..Mixed::default() }
}
