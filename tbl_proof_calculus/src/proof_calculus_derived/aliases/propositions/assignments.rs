use proof_calculus::propositions::assignments::{
    PartialPropositionalAssignment, PartialPropositionalAssignmentConstructor,
    PropositionalAssignment, PropositionalAssignmentConstructor,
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
    pub trait TblPropositionalAssignment<
        PreAssignmentUcompound: UnassignedTblExpressionCompound,
        PostAssignmentProp: TblProposition
    > = PropositionalAssignment<
        UnassignedTblProposition<PreAssignmentUcompound>,
        PostAssignmentProp
    >;
    pub trait TblPropositionalAssignmentConstructor<
        PreAssignmentUcompound: UnassignedTblExpressionCompound,
        PostAssignmentProp: TblProposition,
        Assignment: TblPropositionalAssignment<PreAssignmentUcompound,PostAssignmentProp>
    > = PropositionalAssignmentConstructor<
        UnassignedTblProposition<PreAssignmentUcompound>,
        PostAssignmentProp,
        Assignment,
    >;

    pub trait TblPartialPropositionalAssignment<
        PreAssignmentUcompound: UnassignedTblExpressionCompound,
        PostAssignmentUcompound: UnassignedTblExpressionCompound
    > = PartialPropositionalAssignment<
        UnassignedTblProposition<PreAssignmentUcompound>,
        UnassignedTblProposition<PostAssignmentUcompound>
    >;
    pub trait TblPartialPropositionalAssignmentConstructor<
        PreAssignmentUcompound: UnassignedTblExpressionCompound,
        PostAssignmentUcompound: UnassignedTblExpressionCompound,
        Assignment: TblPartialPropositionalAssignment<PreAssignmentUcompound,PostAssignmentUcompound>
    > = PartialPropositionalAssignmentConstructor<
        UnassignedTblProposition<PreAssignmentUcompound>,
        UnassignedTblProposition<PostAssignmentUcompound>,
        Assignment,
    >;
}
