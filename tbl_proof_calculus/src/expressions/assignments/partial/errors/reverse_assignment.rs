use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};
use proof_calculus::utils::collections::maps::KeyConflictError;

use crate::expressions::{
    paths::TblSubexpressionInExpressionPath, types::{
        assigned::{atom::TblExpressionAtom, subexpressions::OwnedTblExpressionAtomInExpression}, unassigned::{
            UnassignedTblExpression, compound::UnassignedTblExpressionCompound, subexpressions::OwnedTblExpressionVariableInExpression, variable::TblExpressionVariable,
        },
    },
};

pub struct TblPartialReverseAssignmentAtomValueError<Uexpr: UnassignedTblExpression> {
    pub unassigned_atom: TblExpressionAtom,
    pub assigned_expression: Uexpr,
}
pub type TblReverseAssignmentAtomValueConflictErrorInExpression<
    'a,
    Uc: UnassignedTblExpressionCompound,
> = ObjAtPath<'a, TblPartialReverseAssignmentAtomValueError<Uc>, TblSubexpressionInExpressionPath>;
pub type OwnedTblReverseAssignmentAtomValueConflictErrorInExpression<
    Uexpr: UnassignedTblExpression,
> = OwnedObjAtPath<TblPartialReverseAssignmentAtomValueError<Uexpr>, TblSubexpressionInExpressionPath>;

pub struct TblPartialReverseAssignmentCompoundLengthConflictError {
    pub unassigned_length: usize,
    pub assigned_length: usize,
}
pub type TblPartialReverseAssignmentCompoundLengthConflictErrorInExpression<'a> = ObjAtPath<
    'a,
    TblPartialReverseAssignmentCompoundLengthConflictError,
    TblSubexpressionInExpressionPath,
>;
pub type OwnedTblPartialReverseAssignmentCompoundLengthConflictErrorInExpression = OwnedObjAtPath<
    TblPartialReverseAssignmentCompoundLengthConflictError,
    TblSubexpressionInExpressionPath,
>;

pub struct TblPartialReverseAssignmentVariableConflictError<Uexpr: UnassignedTblExpression>(
    pub KeyConflictError<TblExpressionVariable, Uexpr>,
);

pub enum TblPartialReverseAssignmentError<Uexpr: UnassignedTblExpression> {
    AtomValueInequal(OwnedTblReverseAssignmentAtomValueConflictErrorInExpression<Uexpr>),
    CompoundMatchedWithAtom(OwnedTblExpressionAtomInExpression),
    CompoundMatchedWithVariable(OwnedTblExpressionVariableInExpression),
    CompoundLengthConflict(OwnedTblPartialReverseAssignmentCompoundLengthConflictErrorInExpression),
    VariableConflict(TblPartialReverseAssignmentVariableConflictError<Uexpr>),
}
impl<Uexpr: UnassignedTblExpression> TblPartialReverseAssignmentError<Uexpr> {
    pub fn atom_value_conflict(
        unassigned_atom: TblExpressionAtom,
        assigned_expression: Uexpr,
        path: TblSubexpressionInExpressionPath,
    ) -> Self {
        Self::AtomValueInequal(OwnedObjAtPath {
            obj: TblPartialReverseAssignmentAtomValueError {
                unassigned_atom,
                assigned_expression,
            },
            path,
        })
    }
    pub fn compound_matched_with_atom(
        assigned_atom: TblExpressionAtom,
        path: TblSubexpressionInExpressionPath,
    ) -> Self {
        Self::CompoundMatchedWithAtom(OwnedObjAtPath {
            obj: assigned_atom,
            path,
        })
    }
    pub fn compound_matched_with_variable(
        assigned_variable: TblExpressionVariable,
        path: TblSubexpressionInExpressionPath,
    ) -> Self {
        Self::CompoundMatchedWithVariable(OwnedObjAtPath {
            obj: assigned_variable,
            path,
        })
    }
    pub fn compound_length_conflict(
        unassigned_length: usize,
        assigned_length: usize,
        path: TblSubexpressionInExpressionPath,
    ) -> Self {
        Self::CompoundLengthConflict(OwnedObjAtPath {
            obj: TblPartialReverseAssignmentCompoundLengthConflictError {
                unassigned_length,
                assigned_length,
            },
            path,
        })
    }
    pub fn variable_conflict(
        conflict: TblPartialReverseAssignmentVariableConflictError<Uexpr>,
    ) -> Self {
        Self::VariableConflict(conflict)
    }
}
