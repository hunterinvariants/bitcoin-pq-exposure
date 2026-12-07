//! What each class, outcome and code means, in words.

use crate::taxonomy::{ExposureClass, Flag, Outcome, PlanCode, Reason};

pub(super) fn class_meaning(class: ExposureClass) -> &'static str {
    match class {
        ExposureClass::AtRestByType => "the key is in the script itself",
        ExposureClass::AtRestByHistory => "the key has appeared on chain",
        ExposureClass::AtRestDeclared => "the key is known off chain, as declared",
        ExposureClass::SpendOnly => "a hash hides the key until it is spent",
        ExposureClass::NotApplicable => "no elliptic-curve key controls the output",
        ExposureClass::Unknown => "the scanner cannot analyse the script",
    }
}

pub(super) fn outcome(o: Outcome) -> &'static str {
    match o {
        Outcome::Affected => "affected",
        Outcome::AffectedOnSpend => "affected once spent",
        Outcome::NotAffected => "not affected",
        Outcome::Unknown => "unknown",
    }
}

pub(super) fn reason_meaning(r: Reason) -> &'static str {
    match r {
        Reason::P2pk => "the script is a public key followed by OP_CHECKSIG.",
        Reason::BareMultisig => "the script is a bare multisig with valid keys in it.",
        Reason::P2trOutputKey => "a Taproot output: its output key is in the script.",
        Reason::BareOtherKey => "another bare script with a key under a signature check.",
        Reason::SpentSameScript => {
            "a confirmed input spent an output with this script and showed the key, or the script behind its hash."
        }
        Reason::SpentSiblingScript => "a confirmed input spent another script of the same key hash and showed the key.",
        Reason::KeySeenElsewhere => "the key appears elsewhere on chain, in an output or an input.",
        Reason::MempoolReveal => "an unconfirmed transaction shows the key.",
        Reason::XpubShared => "declared: the xpub or descriptor was given to a third party.",
        Reason::SignedMessage => "declared: the key signed a message that left the holder's hands.",
        Reason::LnChannelAnnounced => "declared: the output funds an announced Lightning channel.",
        Reason::ForkChainSpend => "declared: the key spent coins on a chain that forked from Bitcoin.",
        Reason::BroadcastUnconfirmed => "declared: a transaction showing the key was broadcast and never confirmed.",
        Reason::DeclaredOther => "declared: another disclosure off chain, described in its note.",
        Reason::HashedNeverShown => "a hash hides the key, and no reveal was found.",
        Reason::Unspendable => "the output can never be spent.",
        Reason::NoEcKey => "the output can be spent without an elliptic-curve signature.",
        Reason::UnknownWitnessVersion => "a witness version that has no meaning in consensus yet.",
        Reason::UnparsedScript => "a script the scanner does not understand.",
    }
}

pub(super) fn flag_meaning(f: Flag) -> &'static str {
    match f {
        Flag::MultiUtxo => "two or more unspent outputs on one key. The first spend shows the key for all of them.",
        Flag::ScriptUnknown => "P2SH or P2WSH whose contents are unknown, so the keys inside are unknown too.",
        Flag::Uneconomic => "at this feerate a sweep would leave less than the dust limit after its fee.",
    }
}

pub(super) fn plan_code_meaning(c: PlanCode) -> &'static str {
    match c {
        PlanCode::ExposedAtRest => "the key is exposed at rest. Move the coins to the target.",
        PlanCode::HoldNotExposed => {
            "a hash hides the key. Moving the coins would show it and gain nothing. When they are spent, \
             spend the whole group at once."
        }
        PlanCode::HoldUneconomic => "the key is exposed, but a sweep would cost more than it saves.",
        PlanCode::HoldNoKey => "no elliptic-curve key controls the output, so there is no key to move away from.",
        PlanCode::ReviewUnknown => "the scanner cannot analyse the script. A person has to look at it.",
        PlanCode::NoUtxo => "the group holds nothing at this block, so there is nothing to move.",
        PlanCode::Split => "the group needs more than one transaction: its inputs exceed the standard weight.",
        PlanCode::SizeUnknown => {
            "the size of the sweep cannot be computed, because the script behind a hash or the encoding of \
             the key is not known. The group is swept all the same."
        }
        PlanCode::OutsideScanSet => {
            "the keys of the group also hold coins on scripts outside the scan set, which this plan leaves \
             out. Scan those scripts too, for example with the descriptor of their type, to plan them with \
             the rest of the group."
        }
    }
}
