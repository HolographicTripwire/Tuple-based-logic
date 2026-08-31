use proof_calculus::utils::collections::maps::dense_usize_map::DenseUsizeMap;

use crate::expressions::types::unassigned::{UnassignedTblExpression, variable::TblExpressionVariable};


#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DenseTblPartialExpressionAssignment<Uexpr: UnassignedTblExpression>(
    pub DenseUsizeMap<TblExpressionVariable, Uexpr>,
);
pub type DenseTblPartialPropositionAssignment<Uexpr: UnassignedTblExpression> =
    DenseTblPartialExpressionAssignment<Uexpr>;

mod construction {
    use proof_calculus::utils::{
        collections::maps::{KeyConflictError, dense_usize_map::DenseUsizeMap},
        traits::{
            combinable::TryCombine, map::MapWithoutConflicts, try_from_iter::TryFromIterator,
        },
    };

    use crate::expressions::{
        assignments::partial::implementations::dense::DenseTblPartialExpressionAssignment, types::unassigned::{
            UnassignedTblExpression, variable::TblExpressionVariable,
        },
    };

    impl<Uexpr: UnassignedTblExpression> DenseTblPartialExpressionAssignment<Uexpr> {
        pub fn from_iter_unchecked<
            T: IntoIterator<Item = (TblExpressionVariable, Uexpr)>,
        >(
            iter: T,
        ) -> Self {
            Self(DenseUsizeMap::from_iter(iter))
        }
    }
    impl<Uexpr: UnassignedTblExpression> Default for DenseTblPartialExpressionAssignment<Uexpr> {
        fn default() -> Self {
            Self(Default::default())
        }
    }
    impl<Uexpr: UnassignedTblExpression>
        TryFromIterator<(TblExpressionVariable, Uexpr)>
        for DenseTblPartialExpressionAssignment<Uexpr>
    {
        type Error = KeyConflictError<TblExpressionVariable, Uexpr>;
        fn try_from_iter<
            T: IntoIterator<Item = (TblExpressionVariable, Uexpr)>,
        >(
            iter: T,
        ) -> Result<Self, Self::Error> {
            Ok(Self(DenseUsizeMap::try_from_iter_conflictless(
                iter.into_iter(),
            )?))
        }
    }
    impl<Uexpr: UnassignedTblExpression> TryCombine for DenseTblPartialExpressionAssignment<Uexpr> {
        type CombinationError =
            KeyConflictError<TblExpressionVariable, Uexpr>;
        fn try_combine<I: IntoIterator<Item = Self>>(
            assignments: I,
        ) -> Result<Self, Self::CombinationError> {
            Ok(Self(DenseUsizeMap::try_combine_conflictless(
                assignments.into_iter().map(|v| v.0),
            )?))
        }
    }
}
mod map_implementation {
    use proof_calculus::utils::{
        collections::maps::{KeyConflictError, dense_usize_map::DenseUsizeMap},
        traits::map::{Map, MapWithoutConflicts},
    };

    use crate::expressions::{
        assignments::partial::implementations::dense::DenseTblPartialExpressionAssignment, paths::TblSubexpressionInExpressionPath, types::unassigned::{
            UnassignedTblExpression, variable::TblExpressionVariable,
        },
    };
    impl<Uexpr: UnassignedTblExpression>
        Map<TblExpressionVariable, Uexpr>
        for DenseTblPartialExpressionAssignment<Uexpr>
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
        for DenseTblPartialExpressionAssignment<Uexpr>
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
            Ok(Self(DenseUsizeMap::try_combine_conflictless(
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
            Ok(Self(DenseUsizeMap::try_from_iter_conflictless(iter)?))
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
            implementations::
                dense::DenseTblPartialExpressionAssignment
            ,
        }, types::unassigned::UnassignedTblExpression,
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
        > for DenseTblPartialExpressionAssignment<Uexpr>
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
// TODO: consider performance implications of having a From<Vec> implementation for these to leverage From<Vec> of underlying DenseUsizeMap
