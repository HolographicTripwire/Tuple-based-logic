use proof_calculus::proofs::errors::ValidatableInferenceRule;
use trait_aliases::trait_aliases;

use crate::
    proof_calculus_derived::aliases::propositions::types::assigned::TblProposition
;

trait_aliases! {
    pub trait ValidatableTblInferenceRule<P:TblProposition> = ValidatableInferenceRule<P>;
}
