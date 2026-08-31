use std::{fmt::Debug, hash::Hash};

use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};

use crate::expressions::types::unassigned::{
    UnassignedTblExpression, UnassignedTblExpressionEnum, subexpressions::{
        ParentOfUnassignedSubexpressions, immediate::ParentOfImmediateUnassignedSubexpressions,
    },
};

//pub mod r#ref;
pub mod arc;
pub mod r#box;
pub mod rc;

pub trait UnassignedTblExpressionCompound:
    Clone
    + PartialEq
    + Eq
    + Hash
    + Debug
    + ParentOfImmediateUnassignedSubexpressions<Self>
    + ParentOfUnassignedSubexpressions<Self>
{
    type InnerExpr: UnassignedTblExpression;

    fn replace(
        &self,
        to_replace: &UnassignedTblExpressionEnum<Self>,
        replace_with: &UnassignedTblExpressionEnum<Self>,
    ) -> Self;
    fn as_slice(&self) -> &[Self::InnerExpr];
    fn len(&self) -> usize;
}

pub type UnassignedTblExpressionCompoundAtPath<'a, C: UnassignedTblExpressionCompound, Path> =
    ObjAtPath<'a, C, Path>;
pub type OwnedUnassignedTblExpressionCompoundAtPath<C: UnassignedTblExpressionCompound, Path> =
    OwnedObjAtPath<C, Path>;
