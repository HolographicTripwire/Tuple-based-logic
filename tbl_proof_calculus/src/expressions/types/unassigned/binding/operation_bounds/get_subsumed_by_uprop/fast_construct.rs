use proof_calculus::{
    propositions::types::unassigned::binding::bounds::GetBoundsForUpropsSubsumedByUprop,
    utils::collections::binding::binders::GetBinder,
};

use crate::{
    expressions::types::
        assigned::binding::{
            bounds::TblExpressionInsertionBound,
            operation_bounds::get_subsumed_by_uprop::fast_construct::{
                TblFastConstructGetBoundsForExprsSubsumedByUexpr,
                TblFastConstructGetBoundsForPropsSubsumedByUprop,
            },
        }
    ,
    proof_calculus_derived::aliases::propositions::types::unassigned::UnassignedTblProposition,
};

pub type TblFastConstructGetBoundsForUexprsSubsumedByUexpr =
    TblFastConstructGetBoundsForExprsSubsumedByUexpr;
pub type TblFastConstructGetBoundsForUpropsSubsumedByUprop =
    TblFastConstructGetBoundsForPropsSubsumedByUprop;

impl<
    'elem,
    ElemUprop: 'elem + UnassignedTblProposition,
    B: GetBinder<TblExpressionInsertionBound>,
> GetBoundsForUpropsSubsumedByUprop<'elem, ElemUprop, B>
    for TblFastConstructGetBoundsForUexprsSubsumedByUexpr
{
}
