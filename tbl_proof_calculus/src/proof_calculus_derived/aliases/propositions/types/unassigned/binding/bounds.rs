use proof_calculus::{
    propositions::{
        assignments::{PartialPropositionalAssignment, PropositionalAssignment},
        types::unassigned::binding::bounds::{
            GetBoundsForConstructibleUpropsEquivalentToUprop,
            GetBoundsForConstructibleUpropsSubsumedByUprop,
            GetBoundsForConstructibleUpropsSubsumingProp,
            GetBoundsForConstructibleUpropsSubsumingUprop, GetBoundsForUpropIdenticalToUprop,
            GetBoundsForUpropsEquivalentToUprop, GetBoundsForUpropsSubsumedByUprop,
            GetBoundsForUpropsSubsumingProp, GetBoundsForUpropsSubsumingUprop,
            InsertBoundsForUprop,
        },
    },
    utils::collections::binding::binders::{Binder, InsertBinder},
};
use trait_aliases::trait_aliases;

use crate::
    proof_calculus_derived::aliases::propositions::types::{
        assigned::TblProposition, unassigned::UnassignedTblProposition,
    }
;

trait_aliases! {
    // GetUpropsIdenticalToUprop
    pub trait GetBoundsForTblUpropIdenticalToUprop<'a,
        ElemUprop:'a + UnassignedTblProposition,
        B:Binder
    > = GetBoundsForUpropIdenticalToUprop<'a,
        ElemUprop,
        B
    >;

    // GetUpropsEquivalentToUprop
    pub trait GetBoundsForTblUpropsEquivalentToUprop<'a,
        ElemUprop: 'a + UnassignedTblProposition,
        B: Binder
    > = GetBoundsForUpropsEquivalentToUprop<'a,
        ElemUprop,B
    >;
    pub trait GetBoundsForConstructibleTblUpropsEquivalentToUprop<'a,
        MapUprop: 'a + UnassignedTblProposition,
        ElemUprop: 'a + UnassignedTblProposition,
        B: Binder,
        ElemToMapAssignment: PartialPropositionalAssignment<ElemUprop, MapUprop>,
        MapToElemAssignment: PartialPropositionalAssignment<MapUprop, ElemUprop>,
    > = GetBoundsForConstructibleUpropsEquivalentToUprop<'a,
        MapUprop,
        ElemUprop,
        ElemToMapAssignment,
        MapToElemAssignment,
        B,
    >;

    // GetUpropsSubsumingProp
    pub trait GetBoundsForTblUpropsSubsumingProp<'a,
        ElemProp: 'a + TblProposition,
        B: Binder
    > = GetBoundsForUpropsSubsumingProp<'a,
        ElemProp,B
    >;
    pub trait GetBoundsForConstructibleTblUpropsSubsumingProp<'a,
        MapUprop: 'a + UnassignedTblProposition,
        ElemProp: 'a + TblProposition,
        MapToElemAssignment: PropositionalAssignment<MapUprop, ElemProp>,
        B: Binder,
    > = GetBoundsForConstructibleUpropsSubsumingProp<'a,
        MapUprop,
        ElemProp,
        MapToElemAssignment,
        B,
    >;

    // GetUpropsSubsumingUprop
    pub trait GetBoundsForTblUpropsSubsumingUprop<'a,
        ElemUprop: 'a + UnassignedTblProposition,
        B: Binder
    > = GetBoundsForUpropsSubsumingUprop<'a,
        ElemUprop,B
    >;
    pub trait GetBoundsForConstructibleTblUpropsSubsumingUprop<'a,
        MapUprop: 'a + UnassignedTblProposition,
        ElemUprop: 'a + UnassignedTblProposition,
        MapToElemAssignment: PartialPropositionalAssignment<MapUprop, ElemUprop>,
        B: Binder,
    > = GetBoundsForConstructibleUpropsSubsumingUprop<'a,
        MapUprop,
        ElemUprop,
        MapToElemAssignment,
        B,
    >;

    // GetUpropsSubsumedByUprop
    pub trait GetBoundsForTblUpropsSubsumedByUprop<'a,
        ElemUprop: 'a + UnassignedTblProposition,
        B: Binder,
    > = GetBoundsForUpropsSubsumedByUprop<'a,
        ElemUprop,B
    >;
    pub trait GetBoundsForConstructibleTblUpropsSubsumedByUprop<'a,
        ElemUprop: 'a + UnassignedTblProposition,
        MapUprop: 'a + UnassignedTblProposition,
        ElemToMapAssignment: PartialPropositionalAssignment<ElemUprop, MapUprop>,
        B: Binder,
    > = GetBoundsForConstructibleUpropsSubsumedByUprop<'a,
        MapUprop,
        ElemUprop,
        B,
        ElemToMapAssignment,
    >;

    // InsertUprop
    pub trait InsertBoundsForTblUprop<'elem,
        ElemUprop: 'elem + UnassignedTblProposition,
        B: InsertBinder<Self>,
    > = InsertBoundsForUprop<'elem,
        ElemUprop,
        B
    >;
}
