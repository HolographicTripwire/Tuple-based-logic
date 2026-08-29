use proof_calculus::{
    propositions::{
        assignments::PropositionalAssignment,
        types::assigned::binding::bounds::{
            GetBoundsForConstructiblePropsSubsumedByUprop, GetBoundsForPropIdenticalToProp,
            GetBoundsForPropsSubsumedByUprop, InsertBoundsForProp,
        },
    },
    utils::collections::binding::binders::{Binder, InsertBinder},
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
    // GetPropsIdenticalToProp
    pub trait GetBoundsForTblPropIdenticalToProp<'a,
        ElemProp:'a + TblProposition,
        B:Binder
    > = GetBoundsForPropIdenticalToProp<'a,
        ElemProp,
        B
    >;

    // GetPropsSubsumedByUprop
    pub trait GetBoundsForTblPropsSubsumedByUprop<'a,
        ElemUcompound:'a + UnassignedTblExpressionCompound,
        B:Binder
    > = GetBoundsForPropsSubsumedByUprop<'a,
        UnassignedTblProposition<ElemUcompound>,
        B
    >;
    pub trait GetBoundsForConstructibleTblPropsSubsumedByUprop<'a,
        MapProp: 'a + TblProposition,
        ElemUcompound: 'a + UnassignedTblExpressionCompound,
        ElemToMapAssignment: PropositionalAssignment<UnassignedTblProposition<ElemUcompound>, MapProp>,
        B: Binder,
    > = GetBoundsForConstructiblePropsSubsumedByUprop<'a,
        MapProp,
        UnassignedTblProposition<ElemUcompound>,
        ElemToMapAssignment,
        B,
    >;

    // InsertProp
    pub trait InsertBoundsForTblProp<'elem,
        ElemProp: 'elem + TblProposition,
        B: InsertBinder<Self>,
    > = InsertBoundsForProp<'elem,
        ElemProp,
        B
    >;
}
