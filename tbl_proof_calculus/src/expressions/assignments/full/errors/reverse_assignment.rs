use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};
use proof_calculus::utils::collections::maps::KeyConflictError;

use crate::expressions::{
    paths::TblSubexpressionInExpressionPath,
    types::{
        assigned::{
            TblExpression, atom::TblExpressionAtom, subexpressions::OwnedTblExpressionAtomInExpression,
        },
        unassigned::variable::TblExpressionVariable,
    },
};

pub struct TblReverseAssignmentAtomValueError<Expr: TblExpression> {
    pub unassigned_atom: TblExpressionAtom,
    pub assigned_expression: Expr,
}
pub type TblReverseAssignmentAtomValueConflictErrorInExpression<'a, Expr: TblExpression> =
    ObjAtPath<'a, TblReverseAssignmentAtomValueError<Expr>, TblSubexpressionInExpressionPath>;
pub type OwnedTblReverseAssignmentAtomValueConflictErrorInExpression<Expr: TblExpression> =
    OwnedObjAtPath<TblReverseAssignmentAtomValueError<Expr>, TblSubexpressionInExpressionPath>;

pub struct TblReverseAssignmentCompoundLengthConflictError {
    pub unassigned_length: usize,
    pub assigned_length: usize,
}
pub type TblReverseAssignmentCompoundLengthConflictErrorInExpression<'a> = ObjAtPath<
    'a,
    TblReverseAssignmentCompoundLengthConflictError,
    TblSubexpressionInExpressionPath,
>;
pub type OwnedTblReverseAssignmentCompoundLengthConflictErrorInExpression = OwnedObjAtPath<
    TblReverseAssignmentCompoundLengthConflictError,
    TblSubexpressionInExpressionPath,
>;

pub struct TblReverseAssignmentVariableConflictError<Expr: TblExpression>(
    pub KeyConflictError<TblExpressionVariable, Expr>,
);

pub enum TblReverseAssignmentError<Expr: TblExpression> {
    AtomValueInequal(OwnedTblReverseAssignmentAtomValueConflictErrorInExpression<Expr>),
    CompoundMatchedWithAtom(OwnedTblExpressionAtomInExpression),
    CompoundLengthConflict(OwnedTblReverseAssignmentCompoundLengthConflictErrorInExpression),
    VariableConflict(TblReverseAssignmentVariableConflictError<Expr>),
}
impl<Expr: TblExpression> TblReverseAssignmentError<Expr> { pub fn atom_value_conflict( unassigned_atom: TblExpressionAtom, assigned_expression: Expr, path: TblSubexpressionInExpressionPath,
    ) -> Self {
        Self::AtomValueInequal(OwnedObjAtPath {
            obj: TblReverseAssignmentAtomValueError {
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
    pub fn compound_length_conflict(
        unassigned_length: usize,
        assigned_length: usize,
        path: TblSubexpressionInExpressionPath,
    ) -> Self {
        Self::CompoundLengthConflict(OwnedObjAtPath {
            obj: TblReverseAssignmentCompoundLengthConflictError {
                unassigned_length,
                assigned_length,
            },
            path,
        })
    }
    pub fn variable_conflict(conflict: TblReverseAssignmentVariableConflictError<Expr>) -> Self {
        Self::VariableConflict(conflict)
    }
}
