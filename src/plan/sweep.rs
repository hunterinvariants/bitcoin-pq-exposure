//! Sweep transactions: inputs filled up to the standard weight, their
//! virtual size, the fee and the dust threshold (section 10).

use super::feerate::Feerate;
use super::template::{compact_size, InputWeight};

/// The largest weight Bitcoin Core relays by default (`MAX_STANDARD_TX_WEIGHT`).
pub const MAX_STANDARD_TX_WEIGHT: u64 = 400_000;
/// Bitcoin Core's default `-dustrelayfee`, in sat per 1000 vbytes.
pub const DUST_RELAY_SAT_PER_KVB: u64 = 3_000;

/// A sweep transaction: its inputs and one output.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Batch {
    inputs: usize,
    base_bytes: u64,
    witness_bytes: u64,
    with_witness: usize,
}

impl Batch {
    fn add(&mut self, input: InputWeight) {
        self.inputs += 1;
        self.base_bytes += input.base_bytes;
        if let Some(w) = input.witness_bytes {
            self.witness_bytes += w;
            self.with_witness += 1;
        }
    }

    fn weight(&self, output_script_bytes: usize) -> u64 {
        let output = (8 + compact_size(output_script_bytes) + output_script_bytes) as u64;
        let base = 4 + compact_size(self.inputs) as u64 + self.base_bytes + compact_size(1) as u64 + output + 4;
        let witness = if self.with_witness > 0 {
            // marker and flag, and an empty witness for each input without one
            2 + self.witness_bytes + (self.inputs - self.with_witness) as u64
        } else {
            0
        };
        4 * base + witness
    }
}

/// The weight of a transaction with these inputs and one output whose
/// scriptPubKey is `output_script_bytes` long.
pub fn transaction_weight(inputs: &[InputWeight], output_script_bytes: usize) -> u64 {
    let mut batch = Batch::default();
    for &input in inputs {
        batch.add(input);
    }
    batch.weight(output_script_bytes)
}

/// BIP-141 virtual size.
pub fn vbytes(weight: u64) -> u64 {
    weight.div_ceil(4)
}

/// The smallest value an output with a witness program of this script
/// length may carry under Bitcoin Core's default dust rule.
pub fn dust_threshold(output_script_bytes: usize) -> u64 {
    let output = (8 + compact_size(output_script_bytes) + output_script_bytes) as u64;
    DUST_RELAY_SAT_PER_KVB * (output + 67) / 1000
}

/// What a sweep of some inputs to one target costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SweepCost {
    /// The transactions the inputs fill.
    pub transactions: usize,
    /// Their size in vbytes, summed.
    pub vbytes: u64,
    /// Their fees in satoshis, summed.
    pub fee_sat: u64,
}

/// Rule P1: the inputs, in the order given, fill one transaction after the
/// other up to [`MAX_STANDARD_TX_WEIGHT`].
fn fill(inputs: impl IntoIterator<Item = InputWeight>, output_script_bytes: usize) -> Vec<Batch> {
    let mut batches = vec![Batch::default()];
    for input in inputs {
        let current = batches.last_mut().expect("there is always one batch");
        let mut next = current.clone();
        next.add(input);
        if current.inputs > 0 && next.weight(output_script_bytes) > MAX_STANDARD_TX_WEIGHT {
            let mut fresh = Batch::default();
            fresh.add(input);
            batches.push(fresh);
        } else {
            *current = next;
        }
    }
    batches
}

/// How many of the inputs, in the order given, go into each transaction of
/// a sweep (rule P1). The first transaction takes the first inputs.
pub fn batch_sizes(inputs: &[InputWeight], output_script_bytes: usize) -> Vec<usize> {
    fill(inputs.iter().copied(), output_script_bytes).iter().map(|b| b.inputs).collect()
}

/// What a sweep of these inputs, in the order given, costs. Each transaction
/// pays its own fee. The values do not change the cost.
pub fn sweep_cost(inputs: &[(InputWeight, u64)], output_script_bytes: usize, feerate: Feerate) -> SweepCost {
    let batches = fill(inputs.iter().map(|&(input, _)| input), output_script_bytes);
    let sizes: Vec<u64> = batches.iter().map(|b| vbytes(b.weight(output_script_bytes))).collect();
    SweepCost {
        transactions: batches.len(),
        vbytes: sizes.iter().sum(),
        fee_sat: sizes.iter().map(|&v| feerate.fee(v)).sum(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::InputKind;

    #[test]
    fn a_p2wpkh_sweep_is_110_vbytes() {
        let input = InputKind::P2wpkh { key_bytes: 33 }.template().unwrap().weight();
        assert_eq!(input, InputWeight { base_bytes: 41, witness_bytes: Some(108) });
        let weight = transaction_weight(&[input], 22);
        assert_eq!(weight, 438);
        assert_eq!(vbytes(weight), 110);
    }

    #[test]
    fn dust_matches_bitcoin_core() {
        assert_eq!(dust_threshold(22), 294);
        assert_eq!(dust_threshold(34), 330);
    }

    #[test]
    fn large_groups_are_split_at_the_standard_weight() {
        let input = InputKind::P2pkh { key_bytes: 33 }.template().unwrap().weight();
        assert_eq!(input.weight(), 4 * 148);
        let rate: Feerate = "1".parse().unwrap();
        // 675 inputs fit: 4 × (4 + 3 + 675 × 148 + 1 + 31 + 4) = 399,772
        let fits = vec![(input, 1000); 675];
        assert_eq!(sweep_cost(&fits, 22, rate).transactions, 1);
        let more = vec![(input, 1000); 676];
        let cost = sweep_cost(&more, 22, rate);
        assert_eq!(cost.transactions, 2);
        let weights: Vec<InputWeight> = more.iter().map(|&(w, _)| w).collect();
        assert_eq!(batch_sizes(&weights, 22), [675, 1]);
        assert_eq!(cost.vbytes, 99_943 + (10 + 148 + 31));
        assert_eq!(cost.fee_sat, cost.vbytes);
    }
}
