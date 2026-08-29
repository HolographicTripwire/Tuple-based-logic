use proof_calculus::propositions::types::assigned::binding::binders::{
    GetBinderForPropIdenticalToProp, GetBinderForPropsSubsumedByUprop, InsertBinderForProp,
};
use trait_aliases::trait_aliases;

use crate::{
    expressions::types::
        unassigned::compound::UnassignedTblExpressionCompound
    ,
    proof_calculus_derived::aliases::propositions::types::{
        assigned::TblProposition, unassigned::UnassignedTblProposition,
    },
};

trait_aliases! {
    // GetPropIdenticalToProp
    pub trait GetBinderForTblPropIdenticalToProp<
        ElemProp: TblProposition
    > = GetBinderForPropIdenticalToProp<
        ElemProp
    >;

    // GetPropsSubsumedByUprop
    pub trait GetBinderForTblPropsSubsumedByUprop<
        SubsumerElemUprop: UnassignedTblExpressionCompound
    > = GetBinderForPropsSubsumedByUprop<
        UnassignedTblProposition<SubsumerElemUprop>
    >;

    // InsertProp
    pub trait InsertBinderForTblProp<'elem,
        ElemProp: 'elem + TblProposition
    > = InsertBinderForProp<'elem,
        ElemProp
    >;
}
