use std::{fmt::Debug, hash::Hash};

use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};

use crate::expressions::types::assigned::{
    TblExpression,
    subexpressions::{ParentOfImmediateSubexpressions, ParentOfSubexpressions},
};

//pub mod r#ref;
pub mod arc;
pub mod r#box;
pub mod rc;

pub trait TblExpressionCompound: Clone + PartialEq + Eq + Hash + Debug + ParentOfImmediateSubexpressions<Self::InnerExpr> + ParentOfSubexpressions<Self::InnerExpr> {
    type InnerExpr: TblExpression;

    fn replace(&self, to_replace: &Self::InnerExpr, replace_with: &Self::InnerExpr) -> Self;
    fn as_slice(&self) -> &[Self::InnerExpr];
    fn len(&self) -> usize;
}

pub type TblExpressionCompoundAtPath<'a, C: TblExpressionCompound, Path> = ObjAtPath<'a, C, Path>;
pub type OwnedTblExpressionCompoundAtPath<C: TblExpressionCompound, Path> = OwnedObjAtPath<C, Path>;
