use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};
use path_lib_proc_macros::generate_parent_of_children_trait;

use crate::expressions::{
    paths::immediate::ImmediateTblSubexpressionInExpressionPath, types::{
        assigned::
            r#enum::at_path::{OwnedTblExpressionAtPathEnum, TblExpressionAtPathEnum}
        , unassigned::{UnassignedTblExpressionEnum, compound::UnassignedTblExpressionCompound},
    },
};

generate_parent_of_children_trait! {
    UnassignedTblExpressionEnum<C>, ImmediateTblSubexpressionInExpressionPath, (C: UnassignedTblExpressionCompound),
    "immediate_subexpression", "immediate_subexpressions", "ImmediateUnassignedSubexpressions"
}
pub type ImmediateSubexpressionInExpression<'a, Expr> =
    ObjAtPath<'a, Expr, ImmediateTblSubexpressionInExpressionPath>;
pub type ImmediateSubexpressionInExpressionEnum<'a, Expr> =
    TblExpressionAtPathEnum<'a, Expr, ImmediateTblSubexpressionInExpressionPath>;

pub type OwnedImmediateUnassignedSubexpressionInExpression<Expr> =
    OwnedObjAtPath<Expr, ImmediateTblSubexpressionInExpressionPath>;
pub type OwnedImmediateUnassignedSubexpressionInExpressionEnum<Expr> =
    OwnedTblExpressionAtPathEnum<Expr, ImmediateTblSubexpressionInExpressionPath>;
