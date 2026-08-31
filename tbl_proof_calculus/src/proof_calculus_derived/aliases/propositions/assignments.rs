use proof_calculus::propositions::assignments::{
    PartialPropositionalAssignment, PartialPropositionalAssignmentConstructor,
    PropositionalAssignment, PropositionalAssignmentConstructor,
};
use trait_aliases::trait_aliases;

use crate::
    proof_calculus_derived::aliases::propositions::types::{
        assigned::TblProposition, unassigned::UnassignedTblProposition,
    }
;

trait_aliases! {
    pub trait TblPropositionalAssignment<
        PreAssignmentUprop: UnassignedTblProposition,
        PostAssignmentProp: TblProposition
    > = PropositionalAssignment<
        PreAssignmentUprop,
        PostAssignmentProp
    >;
    pub trait TblPropositionalAssignmentConstructor<
        PreAssignmentUprop: UnassignedTblProposition,
        PostAssignmentProp: TblProposition,
        Assignment: TblPropositionalAssignment<PreAssignmentUprop,PostAssignmentProp>
    > = PropositionalAssignmentConstructor<
        PreAssignmentUprop,
        PostAssignmentProp,
        Assignment,
    >;

    pub trait TblPartialPropositionalAssignment<
        PreAssignmentUprop: UnassignedTblProposition,
        PostAssignmentUprop: UnassignedTblProposition
    > = PartialPropositionalAssignment<
        PreAssignmentUprop,
        PostAssignmentUprop
    >;
    pub trait TblPartialPropositionalAssignmentConstructor<
        PreAssignmentUprop: UnassignedTblProposition,
        PostAssignmentUprop: UnassignedTblProposition,
        Assignment: TblPartialPropositionalAssignment<PreAssignmentUprop,PostAssignmentUprop>
    > = PartialPropositionalAssignmentConstructor<
        PreAssignmentUprop,
        PostAssignmentUprop,
        Assignment,
    >;
}
