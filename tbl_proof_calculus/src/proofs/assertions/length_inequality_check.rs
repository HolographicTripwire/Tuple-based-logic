use std::collections::HashSet;

use path_lib::obj_at_path::OwnedObjAtPath;

use crate::expressions::types::assigned::{
    OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath, compound::TblExpressionCompound,
};

pub struct ExpressionLengthInequalityError<Expr: TblExpression, Path> {
    pub expressions: Vec<OwnedObjAtPath<Expr, Path>>,
}
/// Check that the provided [Expressions](ExpressionInInference) have inequal length, returning an error otherwise
pub fn assert_expression_length_inequality<'a, Expr: TblExpression, Path: Clone>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>],
) -> Result<(), ExpressionLengthInequalityError<Expr, Path>> {
    if exprs.len() == 0 {
        panic!("Cannot check length inequality for zero expressions")
    }
    let iter = exprs.iter().map(|o| o.obj.len());
    let mut values = HashSet::new();
    for value in iter {
        if !values.insert(value) {
            return Err(ExpressionLengthInequalityError {
                expressions: exprs.into_iter().map(|x| (*x).clone().into()).collect(),
            });
        }
    }
    Ok(())
}

pub struct FixedLengthExpressionLengthInequalityError<const N: usize, Expr: TblExpression, Path> {
    pub expressions: [OwnedTblExpressionAtPath<Expr, Path>; N],
}
/// Check that the provided [Expressions](ExpressionInInference) have inequal length, returning an error otherwise
pub fn assert_fixed_length_expression_length_inequality<
    'a,
    const N: usize,
    Expr: TblExpression,
    Path: Clone,
>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>; N],
) -> Result<(), FixedLengthExpressionLengthInequalityError<N, Expr, Path>> {
    if N == 0 {
        panic!("Cannot check length inequality for zero expressions")
    }
    let iter = exprs.iter().map(|o| o.obj.len());
    let mut values = HashSet::new();
    for value in iter {
        if !values.insert(value) {
            return Err(FixedLengthExpressionLengthInequalityError {
                expressions: exprs.clone().map(|x| x.clone().into()),
            });
        }
    }
    Ok(())
}
