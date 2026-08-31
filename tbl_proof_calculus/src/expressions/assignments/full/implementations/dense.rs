use proof_calculus::utils::collections::maps::dense_usize_map::DenseUsizeMap;

use crate::expressions::types::{
    assigned::TblExpression,
    unassigned::variable::TblExpressionVariable,
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DenseTblExpressionAssignment<Expr: TblExpression>(
    pub DenseUsizeMap<TblExpressionVariable, Expr>,
);
pub type DenseTblPropositionAssignment<Expr: TblExpression> = DenseTblExpressionAssignment<Expr>;

mod construction {
    use proof_calculus::utils::{
        collections::maps::{KeyConflictError, dense_usize_map::DenseUsizeMap},
        traits::{
            combinable::TryCombine, map::MapWithoutConflicts, try_from_iter::TryFromIterator,
        },
    };

    use crate::expressions::{
        assignments::full::implementations::dense::DenseTblExpressionAssignment,
        types::{
            assigned::TblExpression,
            unassigned::variable::TblExpressionVariable,
        },
    };

    impl<Expr: TblExpression> DenseTblExpressionAssignment<Expr> {
        pub fn from_iter_unchecked<
            T: IntoIterator<Item = (TblExpressionVariable, Expr)>,
        >(
            iter: T,
        ) -> Self {
            Self(DenseUsizeMap::from_iter(iter))
        }
    }
    impl<Expr: TblExpression> Default for DenseTblExpressionAssignment<Expr> {
        fn default() -> Self {
            Self(Default::default())
        }
    }
    impl<Expr: TblExpression> TryFromIterator<(TblExpressionVariable, Expr)>
        for DenseTblExpressionAssignment<Expr>
    {
        type Error = KeyConflictError<TblExpressionVariable, Expr>;
        fn try_from_iter<T: IntoIterator<Item = (TblExpressionVariable, Expr)>>(
            iter: T,
        ) -> Result<Self, Self::Error> {
            Self::try_from_iter_conflictless(iter)
        }
    }
    impl<Expr: TblExpression> TryCombine for DenseTblExpressionAssignment<Expr> {
        type CombinationError = KeyConflictError<TblExpressionVariable, Expr>;
        fn try_combine<I: IntoIterator<Item = Self>>(
            assignments: I,
        ) -> Result<Self, Self::CombinationError> {
            Self::try_combine_conflictless(assignments)
        }
    }
}

mod map_implementation {
    use proof_calculus::utils::{
        collections::maps::dense_usize_map::DenseUsizeMap,
        traits::map::{Map, MapWithoutConflicts},
    };

    use crate::expressions::{
        assignments::full::implementations::dense::DenseTblExpressionAssignment,
        paths::TblSubexpressionInExpressionPath,
        types::{
            assigned::TblExpression,
            unassigned::variable::TblExpressionVariable,
        },
    };
    impl<Expr: TblExpression> Map<TblExpressionVariable, Expr>
        for DenseTblExpressionAssignment<Expr>
    {
        fn get(&self, key: &TblExpressionVariable) -> Option<&Expr> {
            self.0.get(key)
        }
        fn get_mut(&mut self, key: &TblExpressionVariable) -> Option<&mut Expr> {
            self.0.get_mut(key)
        }
        fn insert(
            &mut self,
            key: TblExpressionVariable,
            value: Expr,
        ) -> Option<Expr> {
            self.0.insert(key, value)
        }
        fn remove(&mut self, key: &TblExpressionVariable) -> Option<Expr> {
            self.0.remove(key)
        }
        fn iter<'a>(
            &'a self,
        ) -> impl Iterator<Item = (&'a TblExpressionVariable, &'a Expr)>
        where
            TblExpressionVariable: 'a,
            TblSubexpressionInExpressionPath: 'a,
        {
            self.0.iter()
        }
    }
    impl<Expr: TblExpression> MapWithoutConflicts<TblExpressionVariable, Expr>
        for DenseTblExpressionAssignment<Expr>
    {
        fn insert_conflictless(
            &mut self,
            key: TblExpressionVariable,
            value: Expr,
        ) -> Result<
            (),
            proof_calculus::utils::collections::maps::KeyConflictError<
                TblExpressionVariable,
                Expr,
            >,
        >
        where
            TblSubexpressionInExpressionPath: PartialEq<TblSubexpressionInExpressionPath>,
        {
            self.0.insert_conflictless(key, value)
        }
        fn try_combine_conflictless<I: IntoIterator<Item = Self>>(
            maps: I,
        ) -> Result<
            Self,
            proof_calculus::utils::collections::maps::KeyConflictError<
                TblExpressionVariable,
                Expr,
            >,
        > {
            Ok(Self(DenseUsizeMap::try_combine_conflictless(
                maps.into_iter().map(|v| v.0),
            )?))
        }
        fn try_from_iter_conflictless<
            T: IntoIterator<Item = (TblExpressionVariable, Expr)>,
        >(
            iter: T,
        ) -> Result<
            Self,
            proof_calculus::utils::collections::maps::KeyConflictError<
                TblExpressionVariable,
                Expr,
            >,
        > {
            Ok(Self(DenseUsizeMap::try_from_iter_conflictless(iter)?))
        }
    }
}

mod usage {
    use proof_calculus::propositions::assignments::PropositionalAssignment;

    use crate::{expressions::{
        assignments::full::{
            errors::{
                assignment::TblAssignmentError, reverse_assignment::TblReverseAssignmentError,
            },
            implementations::dense::DenseTblExpressionAssignment,
        }, types::
            assigned::TblExpression
        ,
    }, proof_calculus_derived::aliases::propositions::types::{assigned::TblProposition, unassigned::UnassignedTblProposition}};

    impl<
        Expr: TblExpression + for<'a> From<&'a PostAssignmentExpr>,
        PreAssignmentUexpr: UnassignedTblProposition,
        PostAssignmentExpr: TblProposition
            + for<'a> From<&'a Expr>
            + for<'a> From<&'a PreAssignmentUexpr>
            + FromIterator<PostAssignmentExpr>,
    >
        PropositionalAssignment<
            PreAssignmentUexpr,
            PostAssignmentExpr,
        > for DenseTblExpressionAssignment<Expr>
    {
        type AssignmentError = TblAssignmentError;
        type ReverseAssignmentError = TblReverseAssignmentError<Expr>;
        fn assign(
            &self,
            pre_assignment_uprop: &PreAssignmentUexpr,
        ) -> Result<PostAssignmentExpr, Self::AssignmentError> {
            self.assign_helper::<PreAssignmentUexpr, PostAssignmentExpr>(
                pre_assignment_uprop,
            )
        }
        fn reverse_assign(
            pre_assignment_uprop: &PreAssignmentUexpr,
            post_assignment_prop: &PostAssignmentExpr,
        ) -> Result<Self, Self::ReverseAssignmentError> {
            Self::reverse_assign_helper::<PreAssignmentUexpr, PostAssignmentExpr>(
                pre_assignment_uprop,
                post_assignment_prop,
            )
        }
    }
}
