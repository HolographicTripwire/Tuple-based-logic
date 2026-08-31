use std::collections::HashMap;

use proof_calculus::propositions::assignments::PropositionalAssignment;

use crate::{expressions::{
    assignments::full::{
        errors::{assignment::TblAssignmentError, reverse_assignment::TblReverseAssignmentError},
        implementations::TblAssignmentHelper,
    }, types::{
        assigned::{TblExpression, compound::TblExpressionCompound}, unassigned::
            variable::TblExpressionVariable
        ,
    },
}, proof_calculus_derived::aliases::propositions::types::{assigned::TblProposition, unassigned::UnassignedTblProposition}};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HashTblExpressionAssignment<Expr: TblExpression>(
    pub HashMap<TblExpressionVariable, Expr>,
);
pub type HashTblPropositionAssignment<C: TblExpressionCompound> = HashTblExpressionAssignment<C>;
mod construction {
    use std::collections::HashMap;

    use proof_calculus::utils::{
        collections::maps::KeyConflictError,
        traits::{
            combinable::TryCombine, map::MapWithoutConflicts, try_from_iter::TryFromIterator,
        },
    };

    use crate::expressions::{
        assignments::full::implementations::hash::HashTblExpressionAssignment,
        types::{
            assigned::TblExpression,
            unassigned::variable::TblExpressionVariable,
        },
    };

    impl<Expr: TblExpression> Default for HashTblExpressionAssignment<Expr> {
        fn default() -> Self {
            Self(Default::default())
        }
    }
    impl<Expr: TblExpression> TryFromIterator<(TblExpressionVariable, Expr)>
        for HashTblExpressionAssignment<Expr>
    {
        type Error = KeyConflictError<TblExpressionVariable, Expr>;
        fn try_from_iter<T: IntoIterator<Item = (TblExpressionVariable, Expr)>>(
            iter: T,
        ) -> Result<Self, Self::Error> {
            Ok(Self(HashMap::try_from_iter_conflictless(iter.into_iter())?))
        }
    }
    impl<Expr: TblExpression> TryCombine for HashTblExpressionAssignment<Expr> {
        type CombinationError = KeyConflictError<TblExpressionVariable, Expr>;
        fn try_combine<I: IntoIterator<Item = Self>>(
            assignments: I,
        ) -> Result<Self, Self::CombinationError> {
            Ok(Self(HashMap::try_combine_conflictless(
                assignments.into_iter().map(|v| v.0),
            )?))
        }
    }
    impl<Expr: TblExpression> From<HashMap<TblExpressionVariable, Expr>>
        for HashTblExpressionAssignment<Expr>
    {
        fn from(map: HashMap<TblExpressionVariable, Expr>) -> Self {
            Self(HashMap::from(map))
        }
    }
}
mod deconstruction {
    use std::collections::HashMap;

    use crate::expressions::{
        assignments::full::implementations::hash::HashTblExpressionAssignment,
        types::{
            assigned::TblExpression,
            unassigned::variable::TblExpressionVariable,
        },
    };

    impl<Expr: TblExpression> Into<HashMap<TblExpressionVariable, Expr>>
        for HashTblExpressionAssignment<Expr>
    {
        fn into(self) -> HashMap<TblExpressionVariable, Expr> {
            self.0.into()
        }
    }
}
mod map_implementation {
    use std::collections::HashMap;

    use proof_calculus::utils::traits::map::{Map, MapWithoutConflicts};

    use crate::expressions::{
        assignments::full::implementations::hash::HashTblExpressionAssignment,
        paths::TblSubexpressionInExpressionPath,
        types::{
            assigned::TblExpression,
            unassigned::variable::TblExpressionVariable,
        },
    };
    impl<Expr: TblExpression> Map<TblExpressionVariable, Expr>
        for HashTblExpressionAssignment<Expr>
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
        for HashTblExpressionAssignment<Expr>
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
            Ok(Self(HashMap::try_combine_conflictless(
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
            Ok(Self(HashMap::try_from_iter_conflictless(iter)?))
        }
    }
}
impl<
    Expr: TblExpression + for<'a> From<&'a PostAssignmentProp>,
    PreAssignmentUprop: UnassignedTblProposition,
    PostAssignmentProp: TblProposition
        + for<'a> From<&'a Expr>
        + for<'a> From<&'a PreAssignmentUprop>
        + FromIterator<PostAssignmentProp>,
>
    PropositionalAssignment<
        PreAssignmentUprop,
        PostAssignmentProp,
    > for HashTblExpressionAssignment<Expr>
{
    type AssignmentError = TblAssignmentError;
    type ReverseAssignmentError = TblReverseAssignmentError<Expr>;
    fn assign(
        &self,
        pre_assignment_uprop: &PreAssignmentUprop,
    ) -> Result<PostAssignmentProp, Self::AssignmentError> {
        self.assign_helper::<PreAssignmentUprop, PostAssignmentProp>(pre_assignment_uprop)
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
