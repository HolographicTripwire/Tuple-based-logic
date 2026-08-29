use proof_calculus::proofs::inferences::{Inference, InferenceRule};
use trait_aliases::trait_aliases;

use crate::
    proof_calculus_derived::aliases::propositions::types::assigned::TblProposition
;

//pub struct TblInference<C: CompoundTblExpression,Rule:TblInferenceRule<C>>(pub Inference<TblProposition<C>,Rule>);
pub type TblInference<P: TblProposition, Rule: TblInferenceRule<P>> =
    Inference<P, Rule>;

trait_aliases! {
    pub trait TblInferenceRule<P: TblProposition> = InferenceRule<P>;
}
