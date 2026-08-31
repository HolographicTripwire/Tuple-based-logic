use proof_calculus::propositions::types::unassigned::binding::binders::{
    GetBinderForUpropEquivalentToUprop, GetBinderForUpropIdenticalToUprop,
    GetBinderForUpropsSubsumedByUprop, GetBinderForUpropsSubsumingProp,
    GetBinderForUpropsSubsumingUprop, InsertBinderForUprop,
};
use trait_aliases::trait_aliases;

use crate::
    proof_calculus_derived::aliases::propositions::types::{
        assigned::TblProposition, unassigned::UnassignedTblProposition,
    }
;

trait_aliases! {
    // GetUpropIdenticalToUprop
    pub trait GetBinderForTblUpropIdenticalToUprop<
        ElemUprop: UnassignedTblProposition
    > = GetBinderForUpropIdenticalToUprop<
        ElemUprop
    >;
    // GetUpropEquivalentToUprop
    pub trait GetBinderForTblUpropEquivalentToUprop<
        ElemUprop: UnassignedTblProposition
    > = GetBinderForUpropEquivalentToUprop<
        ElemUprop
    >;

    // GetUpropsSubsumedByUprop
    pub trait GetBinderForTblUpropsSubsumedByUprop<
        SubsumerElemUprop: UnassignedTblProposition
    > = GetBinderForUpropsSubsumedByUprop<
        SubsumerElemUprop
    >;
    // GetUpropsSubsumingProp
    pub trait GetBinderForTblUpropsSubsumingProp<
        SubsumedElemProp: TblProposition
    > = GetBinderForUpropsSubsumingProp<
        SubsumedElemProp
    >;
    // GetUpropsSubsumingUprop
    pub trait GetBinderForTblUpropsSubsumingUprop<
        SubsumedElemUprop: UnassignedTblProposition
    > = GetBinderForUpropsSubsumingUprop<
        SubsumedElemUprop
    >;

    // InsertUprop
    pub trait InsertBinderForTblUprop<
        'elem,
        ElemUprop: 'elem + UnassignedTblProposition>
    = InsertBinderForUprop<
        'elem,
        ElemUprop
    >;
}
