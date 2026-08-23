use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};
use path_lib_proc_macros::generate_parent_of_children_trait;

use crate::expressions::{
    paths::{
        TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
    },
    types::assigned::{
        TblExpression,
        atom::TblExpressionAtom,
        r#enum::at_path::{OwnedTblExpressionAtPathEnum, TblExpressionAtPathEnum},
    },
};

pub mod iterators;

pub type TblExpressionAtomInExpression<'a> =
    ObjAtPath<'a, TblExpressionAtom, TblSubexpressionInExpressionPath>;
pub type OwnedTblExpressionAtomInExpression =
    OwnedObjAtPath<TblExpressionAtom, TblSubexpressionInExpressionPath>;

pub type TblExpressionCompoundInExpression<'a, E: TblExpression> =
    ObjAtPath<'a, E, TblSubexpressionInExpressionPath>;
pub type OwnedTblExpressionCompoundInExpression<E: TblExpression> =
    OwnedObjAtPath<E, TblSubexpressionInExpressionPath>;

generate_parent_of_children_trait! {
    Expr, ImmediateTblSubexpressionInExpressionPath, (Expr: TblExpression),
    "immediate_subexpression", "immediate_subexpressions", "ImmediateSubexpressions"
}
pub type ImmediateSubexpressionInExpression<'a, Expr: TblExpression> =
    ObjAtPath<'a, Expr, ImmediateTblSubexpressionInExpressionPath>;
pub type ImmediateSubexpressionInExpressionEnum<'a, Expr: TblExpression> =
    TblExpressionAtPathEnum<'a, Expr, ImmediateTblSubexpressionInExpressionPath>;

pub type OwnedImmediateSubexpressionInExpression<Expr: TblExpression> =
    OwnedObjAtPath<Expr, ImmediateTblSubexpressionInExpressionPath>;
pub type OwnedImmediateSubexpressionInExpressionEnum<Expr: TblExpression> =
    OwnedTblExpressionAtPathEnum<Expr, ImmediateTblSubexpressionInExpressionPath>;

generate_parent_of_children_trait! {
    E, TblSubexpressionInExpressionPath, (E: TblExpression),
    "subexpression", "subexpressions", "Subexpressions"
}

pub type TblSubexpressionInExpression<'a, Expr: TblExpression> =
    ObjAtPath<'a, Expr, TblSubexpressionInExpressionPath>;
pub type OwnedTblSubexpressionInExpression<Expr: TblExpression> =
    OwnedObjAtPath<Expr, TblSubexpressionInExpressionPath>;
