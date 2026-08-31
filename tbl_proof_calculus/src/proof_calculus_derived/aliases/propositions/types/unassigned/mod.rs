use proof_calculus::propositions::types::unassigned::UnassignedProposition;

use crate::expressions::types::unassigned::
    UnassignedTblExpression
;

use trait_aliases::trait_aliases;

pub mod binding;

trait_aliases!{
    pub trait UnassignedTblProposition = UnassignedTblExpression + UnassignedProposition;
}
