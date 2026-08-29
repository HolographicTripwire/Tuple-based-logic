use proof_calculus::propositions::types::assigned::Proposition;
use trait_aliases::trait_aliases;

use crate::{
    expressions::types::assigned::TblExpression , proof_calculus_derived::path_composites::OwnedTblPropositionInProof,
};

pub mod binding;

trait_aliases!{
    pub trait TblProposition = TblExpression + Proposition;
}
pub type TblPropositionInSequentialProof<P: TblProposition> = OwnedTblPropositionInProof<P>;

