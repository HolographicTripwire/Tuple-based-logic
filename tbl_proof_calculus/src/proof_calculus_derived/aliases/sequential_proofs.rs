use proof_calculus::proofs::sequential::SequentialProof;

use crate::{
    proof_calculus_derived::aliases::{
        inferences::TblInferenceRule, propositions::types::assigned::TblProposition,
    },
};

pub struct SequentialTblProof<P: TblProposition, Rule: TblInferenceRule<P>>(
    pub SequentialProof<P, Rule>,
);
//pub type SequentialTblProof<C: CompoundTblExpression,Rule: TblInferenceRule<C>> = SequentialProof<TblProposition<C>,Rule>;
