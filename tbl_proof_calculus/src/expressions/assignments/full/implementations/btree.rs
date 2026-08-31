use std::collections::BTreeMap;

use crate::expressions::types::{
    assigned::{TblExpression},
    unassigned::variable::TblExpressionVariable,
};

#[derive(Clone, PartialEq, Eq, Debug, Hash)]
pub struct BTreeTblExpressionAssignment<Expr: TblExpression>(
    pub BTreeMap<TblExpressionVariable, Expr>,
);
pub type BTreeTblPropositionAssignment<Expr: TblExpression> = BTreeTblExpressionAssignment<Expr>;

mod construction {
    use std::collections::BTreeMap;

    use proof_calculus::utils::{
        collections::maps::KeyConflictError,
        traits::{
            combinable::TryCombine, map::MapWithoutConflicts, try_from_iter::TryFromIterator,
        },
    };

    use crate::expressions::{
        assignments::full::implementations::btree::BTreeTblExpressionAssignment,
        types::{
            assigned::TblExpression,
            unassigned::variable::TblExpressionVariable,
        },
    };

    impl<Expr: TblExpression> Default for BTreeTblExpressionAssignment<Expr> {
        fn default() -> Self {
            Self(Default::default())
        }
    }
    impl<Expr: TblExpression> From<BTreeMap<TblExpressionVariable, Expr>>
        for BTreeTblExpressionAssignment<Expr>
    {
        fn from(map: BTreeMap<TblExpressionVariable, Expr>) -> Self {
            Self(BTreeMap::from(map))
        }
    }
    impl<Expr: TblExpression> TryFromIterator<(TblExpressionVariable, Expr)>
        for BTreeTblExpressionAssignment<Expr>
    {
        type Error = KeyConflictError<TblExpressionVariable, Expr>;
        fn try_from_iter<T: IntoIterator<Item = (TblExpressionVariable, Expr)>>(
            iter: T,
        ) -> Result<Self, Self::Error> {
            Self::try_from_iter_conflictless(iter)
        }
    }
    impl<Expr: TblExpression> TryCombine for BTreeTblExpressionAssignment<Expr> {
        type CombinationError = KeyConflictError<TblExpressionVariable, Expr>;
        fn try_combine<I: IntoIterator<Item = Self>>(
            assignments: I,
        ) -> Result<Self, Self::CombinationError> {
            Self::try_combine_conflictless(assignments)
        }
    }
}
mod deconstruction {
    use std::collections::BTreeMap;

    use crate::expressions::{
        assignments::full::implementations::btree::BTreeTblExpressionAssignment,
        types::{
            assigned::{TblExpression},
            unassigned::variable::TblExpressionVariable,
        },
    };

    impl<Expr: TblExpression> Into<BTreeMap<TblExpressionVariable, Expr>>
        for BTreeTblExpressionAssignment<Expr>
    {
        fn into(self) -> BTreeMap<TblExpressionVariable, Expr> {
            self.0.into()
        }
    }
}

mod map_implementation {
    use std::collections::BTreeMap;

    use proof_calculus::utils::traits::map::{Map, MapWithoutConflicts};

    use crate::expressions::{
        assignments::full::implementations::btree::BTreeTblExpressionAssignment,
        paths::TblSubexpressionInExpressionPath,
        types::{
            assigned::TblExpression,
            unassigned::variable::TblExpressionVariable,
        },
    };
    impl<Expr: TblExpression> Map<TblExpressionVariable, Expr>
        for BTreeTblExpressionAssignment<Expr>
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
        for BTreeTblExpressionAssignment<Expr>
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
            Ok(Self(BTreeMap::try_combine_conflictless(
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
            Ok(Self(BTreeMap::try_from_iter_conflictless(iter)?))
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
            implementations::btree::BTreeTblExpressionAssignment,
        }, types::
            assigned::TblExpression
        ,
    }, proof_calculus_derived::aliases::propositions::types::{assigned::TblProposition, unassigned::UnassignedTblProposition}};

    impl<
        Expr: TblExpression + for<'a> From<&'a PostAssignmentProp>,
        PreAssignmentUprop: UnassignedTblProposition,
        PostAssignmentProp: TblProposition
            + for<'a> From<&'a Expr>
            + for<'a> From<&'a PreAssignmentUprop>
    >
        PropositionalAssignment<
            PreAssignmentUprop,
            PostAssignmentProp,
        > for BTreeTblExpressionAssignment<Expr>
    {
        type AssignmentError = TblAssignmentError;
        type ReverseAssignmentError = TblReverseAssignmentError<Expr>;
        fn assign(
            &self,
            pre_assignment_uprop: &PreAssignmentUprop,
        ) -> Result<PostAssignmentProp, Self::AssignmentError> {
            self.assign_helper::<PreAssignmentUprop, PostAssignmentProp>(
                pre_assignment_uprop,
            )
        }
        fn reverse_assign(
            pre_assignment_uprop: &PreAssignmentUprop,
            post_assignment_prop: &PostAssignmentProp,
        ) -> Result<Self, Self::ReverseAssignmentError> {
            Self::reverse_assign_helper::<PreAssignmentUprop, PostAssignmentProp>(
                pre_assignment_uprop,
                post_assignment_prop,
            )
        }
    }
}
