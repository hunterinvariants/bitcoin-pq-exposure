//! One unsigned transaction as a PSBT (rules T4 and T6), and its fee read
//! back from the PSBT alone (rule T5).

use super::destination::Derived;
use super::BuildError;
use crate::plan::InputKind;
use crate::scan::Coin;
use crate::script::{hash160, p2sh_script, sha256};
use crate::source::TransactionSource;
use bitcoin::absolute::LockTime;
use bitcoin::psbt::{Input, Psbt};
use bitcoin::transaction::Version;
use bitcoin::{consensus, Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Txid, Witness};
use miniscript::descriptor::{DefiniteDescriptorKey, Descriptor};
use miniscript::psbt::PsbtExt;
use miniscript::{ForEachKey, MiniscriptKey};
use std::str::FromStr;

/// `0xfffffffd`: the transaction can be replaced by one that pays more
/// (BIP-125), and its lock time is in force.
const SEQUENCE: Sequence = Sequence::ENABLE_RBF_NO_LOCKTIME;

/// The transaction that spends `coins`, in this order, to `destination`.
pub(super) fn unsigned(
    coins: &[Coin],
    destination: &Derived,
    value_sat: u64,
    lock_height: u32,
    transactions: &dyn TransactionSource,
) -> Result<Psbt, BuildError> {
    let mut input = Vec::new();
    for coin in coins {
        let txid = Txid::from_str(&coin.txid).map_err(|_| mismatch(coin, "the txid cannot be read"))?;
        input.push(TxIn {
            previous_output: OutPoint { txid, vout: coin.vout },
            script_sig: ScriptBuf::new(),
            sequence: SEQUENCE,
            witness: Witness::new(),
        });
    }
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::from_height(lock_height)
            .map_err(|e| BuildError::Request(format!("lock time {lock_height}: {e}")))?,
        input,
        output: vec![TxOut {
            value: Amount::from_sat(value_sat),
            script_pubkey: ScriptBuf::from_bytes(destination.script_pubkey.clone()),
        }],
    };
    let mut psbt = Psbt::from_unsigned_tx(tx).expect("a transaction without scriptSig or witness is unsigned");
    for (coin, input) in coins.iter().zip(&mut psbt.inputs) {
        let previous = previous_transaction(coin, transactions)?;
        let spent = previous.output[coin.vout as usize].clone();
        describe_input(input, coin, spent)?;
        input.non_witness_utxo = Some(previous);
    }
    for (index, coin) in coins.iter().enumerate() {
        if let Some(descriptor) = &coin.descriptor {
            add_key_origins(&mut psbt, index, coin, descriptor)?;
        }
    }
    psbt.update_output_with_descriptor(0, &destination.descriptor)
        .map_err(|e| BuildError::Request(format!("destination index {}: {e:?}", destination.index)))?;
    Ok(psbt)
}

/// The fee a PSBT pays: the outputs it spends, read from the previous
/// transactions it carries, minus its own outputs. `None` where a previous
/// transaction is missing or is not the one its input names.
pub(super) fn fee_sat(psbt: &Psbt) -> Option<u64> {
    let mut spent = 0u64;
    for (txin, input) in psbt.unsigned_tx.input.iter().zip(&psbt.inputs) {
        let previous = input.non_witness_utxo.as_ref()?;
        if previous.compute_txid() != txin.previous_output.txid {
            return None;
        }
        let output = previous.output.get(txin.previous_output.vout as usize)?;
        spent = spent.checked_add(output.value.to_sat())?;
    }
    let paid = psbt.unsigned_tx.output.iter().try_fold(0u64, |sum, o| sum.checked_add(o.value.to_sat()))?;
    spent.checked_sub(paid)
}

fn mismatch(coin: &Coin, what: &str) -> BuildError {
    BuildError::Mismatch(format!("{}:{}: {what}", coin.txid, coin.vout))
}

/// The transaction `coin` is an output of, checked against the scan: it
/// hashes to the txid, and the output has the script and the value the scan
/// reported.
fn previous_transaction(coin: &Coin, transactions: &dyn TransactionSource) -> Result<Transaction, BuildError> {
    let raw = transactions.transaction(&coin.txid)?;
    let tx: Transaction =
        consensus::deserialize(&raw).map_err(|e| mismatch(coin, &format!("the transaction cannot be read: {e}")))?;
    let txid = tx.compute_txid().to_string();
    if txid != coin.txid {
        return Err(mismatch(coin, &format!("the backend sent transaction {txid}")));
    }
    let output =
        tx.output.get(coin.vout as usize).ok_or_else(|| mismatch(coin, "the transaction has no such output"))?;
    if output.script_pubkey.as_bytes() != coin.script_pubkey.as_slice() || output.value.to_sat() != coin.value_sat {
        return Err(mismatch(coin, "the output is not the one the scan reported"));
    }
    Ok(tx)
}

/// The origins of the keys behind an input whose script comes from an
/// account, from the account's descriptor at that script: the BIP-32
/// derivation of each key, and for P2TR the internal key, the merkle root,
/// the leaf scripts and the origins of their keys (BIP-371). A signer finds
/// its keys by them. The descriptor must give the script the input spends.
fn add_key_origins(psbt: &mut Psbt, index: usize, coin: &Coin, descriptor: &str) -> Result<(), BuildError> {
    let descriptor = Descriptor::<DefiniteDescriptorKey>::from_str(descriptor)
        .map_err(|_| mismatch(coin, "the descriptor of its account cannot be read"))?;
    // A PSBT names each key in its compressed form, which is not the key a
    // script with an uncompressed key shows: such a descriptor gives none.
    if descriptor.for_any_key(|key| key.is_uncompressed()) {
        return Ok(());
    }
    psbt.update_input_with_descriptor(index, &descriptor)
        .map_err(|_| mismatch(coin, "the descriptor of its account does not give its script"))
}

/// What a signer needs besides the previous transaction: the output spent,
/// for a segwit input, and the scripts behind the hashes.
fn describe_input(input: &mut Input, coin: &Coin, spent: TxOut) -> Result<(), BuildError> {
    let kind = coin.kind.as_ref().ok_or_else(|| mismatch(coin, "what spending it takes is not known"))?;
    let spk = coin.script_pubkey.as_slice();
    let p2wsh = |ws: &[u8]| [&[0x00, 0x20][..], &sha256(ws)].concat();
    let checked = |script: Vec<u8>, commits_to: Vec<u8>, name: &str| {
        if commits_to == spk {
            Ok(ScriptBuf::from_bytes(script))
        } else {
            Err(mismatch(coin, &format!("the {name} does not match the script")))
        }
    };
    match kind {
        InputKind::P2pk | InputKind::P2pkh { .. } | InputKind::BareMultisig { .. } => {}
        InputKind::P2wpkh { .. } | InputKind::P2trKeyPath => input.witness_utxo = Some(spent),
        InputKind::P2shP2wpkh { .. } => {
            let rs = coin.redeem_script.clone().ok_or_else(|| mismatch(coin, "the redeem script is not known"))?;
            input.redeem_script = Some(checked(rs.clone(), p2sh_script(&hash160(&rs)), "redeem script")?);
            input.witness_utxo = Some(spent);
        }
        InputKind::P2sh { redeem_script } => {
            let commits = p2sh_script(&hash160(redeem_script));
            input.redeem_script = Some(checked(redeem_script.clone(), commits, "redeem script")?);
        }
        InputKind::P2shP2wsh { witness_script } => {
            let rs = p2wsh(witness_script);
            input.redeem_script = Some(checked(rs.clone(), p2sh_script(&hash160(&rs)), "witness script")?);
            input.witness_script = Some(ScriptBuf::from_bytes(witness_script.clone()));
            input.witness_utxo = Some(spent);
        }
        InputKind::P2wsh { witness_script } => {
            input.witness_script = Some(checked(witness_script.clone(), p2wsh(witness_script), "witness script")?);
            input.witness_utxo = Some(spent);
        }
    }
    Ok(())
}
