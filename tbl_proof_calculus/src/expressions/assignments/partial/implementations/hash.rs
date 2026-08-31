use std::collections::HashMap;

use crate::expressions::types::{
    assigned::compound::TblExpressionCompound, unassigned::{
        UnassignedTblExpression, variable::TblExpressionVariable,
    },
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HashTblPartialExpressionAssignment<
    PostAssignmentUexpr: UnassignedTblExpression,
>(pub HashMap<TblExpressionVariable, PostAssignmentUexpr>);
pub type HashTblPartialPropositionAssignment<PostAssignmentUcompound: TblExpressionCompound> =
    HashTblPartialExpressionAssignment<PostAssignmentUcompound>;

mod construction {
    use std::collections::HashMap;

    use proof_calculus::utils::{
        collections::maps::KeyConflictError,
        traits::{
            combinable::TryCombine, map::MapWithoutConflicts, try_from_iter::TryFromIterator,
        },
    };

    use crate::expressions::{
        assignments::partial::implementations::hash::HashTblPartialExpressionAssignment, types::unassigned::{
            UnassignedTblExpression, variable::TblExpressionVariable,
        },
    };

    impl<PostAssignmentUexpr: UnassignedTblExpression> Default
        for HashTblPartialExpressionAssignment<PostAssignmentUexpr>
    {
        fn default() -> Self {
            Self(Default::default())
        }
    }
    impl<PostAssignmentUexpr: UnassignedTblExpression>
        From<HashMap<TblExpressionVariable, PostAssignmentUexpr>>
        for HashTblPartialExpressionAssignment<PostAssignmentUexpr>
    {
        fn from(
            map: HashMap<TblExpressionVariable, PostAssignmentUexpr>,
        ) -> Self {
            Self(map)
        }
    }
    impl<PostAssignmentUexpr: UnassignedTblExpression>
        TryFromIterator<(
            TblExpressionVariable,
            PostAssignmentUexpr,
        )> for HashTblPartialExpressionAssignment<PostAssignmentUexpr>
    {
        type Error = KeyConflictError<
            TblExpressionVariable,
            PostAssignmentUexpr,
        >;
        fn try_from_iter<
            T: IntoIterator<
                Item = (
                    TblExpressionVariable,
                    PostAssignmentUexpr,
                ),
            >,
        >(
            iter: T,
        ) -> Result<Self, Self::Error> {
            Ok(Self(HashMap::try_from_iter_conflictless(iter.into_iter())?))
        }
    }
    impl<PostAssignmentUexpr: UnassignedTblExpression> TryCombine
        for HashTblPartialExpressionAssignment<PostAssignmentUexpr>
    {
        type CombinationError = KeyConflictError<
            TblExpressionVariable,
            PostAssignmentUexpr,
        >;
        fn try_combine<I: IntoIterator<Item = Self>>(
            assignments: I,
        ) -> Result<Self, Self::CombinationError> {
            Ok(Self(HashMap::try_combine_conflictless(
                assignments.into_iter().map(|v| v.0),
            )?))
        }
    }
}
mod deconstruction {
    use std::collections::HashMap;

    use crate::expressions::{
        assignments::partial::implementations::hash::HashTblPartialExpressionAssignment, types::unassigned::{
            UnassignedTblExpression, variable::TblExpressionVariable,
        },
    };

    impl<PostAssignmentUexpr: UnassignedTblExpression>
        Into<HashMap<TblExpressionVariable, PostAssignmentUexpr>>
        for HashTblPartialExpressionAssignment<PostAssignmentUexpr>
    {
        fn into(
            self,
        ) -> HashMap<TblExpressionVariable, PostAssignmentUexpr>
        {
            self.0
        }
    }
}

mod map_implementation {
    use std::collections::HashMap;

    use proof_calculus::utils::{
        collections::maps::KeyConflictError,
        traits::map::{Map, MapWithoutConflicts},
    };

    use crate::expressions::{
        assignments::partial::implementations::hash::HashTblPartialExpressionAssignment, paths::TblSubexpressionInExpressionPath, types::unassigned::{
            UnassignedTblExpression, variable::TblExpressionVariable,
        },
    };
    impl<Uexpr: UnassignedTblExpression>
        Map<TblExpressionVariable, Uexpr>
        for HashTblPartialExpressionAssignment<Uexpr>
    {
        fn get(&self, key: &TblExpressionVariable) -> Option<&Uexpr> {
            self.0.get(key)
        }
        fn get_mut(
            &mut self,
            key: &TblExpressionVariable,
        ) -> Option<&mut Uexpr> {
            self.0.get_mut(key)
        }
        fn insert(
            &mut self,
            key: TblExpressionVariable,
            value: Uexpr,
        ) -> Option<Uexpr> {
            self.0.insert(key, value)
        }
        fn remove(&mut self, key: &TblExpressionVariable) -> Option<Uexpr> {
            self.0.remove(key)
        }
        fn iter<'a>(
            &'a self,
        ) -> impl Iterator<Item = (&'a TblExpressionVariable, &'a Uexpr)>
        where
            TblExpressionVariable: 'a,
            TblSubexpressionInExpressionPath: 'a,
        {
            self.0.iter()
        }
    }
    impl<Uexpr: UnassignedTblExpression>
        MapWithoutConflicts<TblExpressionVariable, Uexpr>
        for HashTblPartialExpressionAssignment<Uexpr>
    {
        fn insert_conflictless(
            &mut self,
            key: TblExpressionVariable,
            value: Uexpr,
        ) -> Result<(), KeyConflictError<TblExpressionVariable, Uexpr>>
        {
            self.0.insert_conflictless(key, value)
        }
        fn try_combine_conflictless<I: IntoIterator<Item = Self>>(
            maps: I,
        ) -> Result<Self, KeyConflictError<TblExpressionVariable, Uexpr>>
        {
            Ok(Self(HashMap::try_combine_conflictless(
                maps.into_iter().map(|v| v.0),
            )?))
        }
        fn try_from_iter_conflictless<
            T: IntoIterator<Item = (TblExpressionVariable, Uexpr)>,
        >(
            iter: T,
        ) -> Result<
            Self,
            proof_calculus::utils::collections::maps::KeyConflictError<
                TblExpressionVariable,
                Uexpr,
            >,
        > {
            Ok(Self(HashMap::try_from_iter_conflictless(iter)?))
        }
    }
}

mod usage {
    use proof_calculus::propositions::assignments::PartialPropositionalAssignment;

    use crate::{expressions::{
        assignments::partial::{
            errors::{
                assignment::TblPartialAssignmentError,
                reverse_assignment::TblPartialReverseAssignmentError,
            },
            implementations::{
                TblPartialAssignmentHelper, hash::HashTblPartialExpressionAssignment,
            },
        }, types::unassigned::{UnassignedTblExpression},
    }, proof_calculus_derived::aliases::propositions::types::unassigned::UnassignedTblProposition};

    impl<
        Uexpr: UnassignedTblExpression + for<'a> From<&'a PostAssignmentUprop>,
        PreAssignmentUprop: UnassignedTblProposition,
        PostAssignmentUprop: UnassignedTblProposition
            + for<'a> From<&'a Uexpr>
            + for<'a> From<&'a PreAssignmentUprop>
    >
        PartialPropositionalAssignment<
            PreAssignmentUprop,
            PostAssignmentUprop,
        > for HashTblPartialExpressionAssignment<Uexpr>
    {
        type AssignmentError = TblPartialAssignmentError;
        type ReverseAssignmentError = TblPartialReverseAssignmentError<Uexpr>;
        fn assign(
            &self,
            unassigned: &PreAssignmentUprop,
        ) -> Result<PostAssignmentUprop, Self::AssignmentError>
        {
            self.partial_assign_helper(unassigned)
        }
        fn reverse_assign(
            unassigned: &PreAssignmentUprop,
            assigned: &PostAssignmentUprop,
        ) -> Result<Self, Self::ReverseAssignmentError> {
            Self::partial_reverse_assign_helper(unassigned, assigned)
        }
    }
}
