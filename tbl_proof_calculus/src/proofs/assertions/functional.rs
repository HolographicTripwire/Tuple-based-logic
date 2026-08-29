use itertools::Either;
use path_lib::obj_at_path::ObjAtPath;

use crate::{
    expressions::{
        paths::immediate::ImmediateTblSubexpressionInExpressionPath,
        types::assigned::{
            OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath,
            subexpressions::ParentOfImmediateSubexpressions,
        },
    },
    proofs::assertions::{
        ExpressionCheckInatomicError, ExpressionLengthCheckError, ExpressionValueCheckError,
        assert_expression_value, expression_as_slice,
    },
};

#[derive(Clone)]
pub enum UnwrapInvocationExpressionError<
    Expr1: TblExpression,
    Expr1Path: Clone,
    Expr1Inner: TblExpression,
    Expr1InnerPath,
    Expr2: TblExpression,
> {
    ExpressionAtomic(ExpressionCheckInatomicError<Expr1Path>),
    NoFirstElement(OwnedTblExpressionAtPath<Expr1, Expr1Path>),
    WrongHead(ExpressionValueCheckError<Expr1Inner, Expr1InnerPath, Expr2>),
}

/// Take an expression, and if it is in the form (expected_head, e1, e2, ..., en) return [e1, e2, ..., en], otherwise return an Error
pub fn unwrap_invocation_expression<
    'a,
    Expr1: TblExpression + ParentOfImmediateSubexpressions<Expr1Inner>,
    Expr1Path: Clone,
    Expr1Inner: TblExpression + PartialEq<Expr2>,
    Expr1InnerPath: Clone + From<(Expr1Path, ImmediateTblSubexpressionInExpressionPath)>,
    Expr2: TblExpression,
>(
    invocation: &'a ObjAtPath<'a, Expr1, Expr1Path>,
    expected_head: &Expr2,
) -> Result<
    Box<[ObjAtPath<'a, Expr1Inner, Expr1InnerPath>]>,
    UnwrapInvocationExpressionError<Expr1, Expr1Path, Expr1Inner, Expr1InnerPath, Expr2>,
> {
    let vec: Box<[ObjAtPath<'_, Expr1Inner, Expr1InnerPath>]> = expression_as_slice(invocation)
        .map_err(|e| UnwrapInvocationExpressionError::ExpressionAtomic(e))?;
    let (head, tail) = vec
        .split_first()
        .ok_or(UnwrapInvocationExpressionError::NoFirstElement(
            invocation.clone().into(),
        ))?;
    let x = assert_expression_value(head, expected_head)
        .map_err(|e| UnwrapInvocationExpressionError::WrongHead(e));
    x?;
    Ok(tail.into())
}

/// Take an expression, and if it is in the form (expected_head, e1, e2, ..., en) where n = N return [e1, e2, ..., en], otherwise return an Error
pub fn unwrap_fixed_length_invocation_expression<
    'a,
    const N: usize,
    Expr1: TblExpression + ParentOfImmediateSubexpressions<Expr1Inner> + PartialEq<Expr1Inner>,
    Expr1Path: Clone,
    Expr1Inner: TblExpression + PartialEq<Expr2>,
    Expr1InnerPath: Clone + From<(Expr1Path, ImmediateTblSubexpressionInExpressionPath)>,
    Expr2: TblExpression,
>(
    invocation: &'a TblExpressionAtPath<'a, Expr1, Expr1Path>,
    expected_head: &Expr2,
) -> Result<
    Box<[TblExpressionAtPath<'a, Expr1Inner, Expr1InnerPath>; N]>,
    Either<
        UnwrapInvocationExpressionError<Expr1, Expr1Path, Expr1Inner, Expr1InnerPath, Expr2>,
        ExpressionLengthCheckError<Expr1, Expr1Path>,
    >,
> {
    let tail =
        unwrap_invocation_expression(invocation, expected_head).map_err(|err| Either::Left(err))?;
    // let vec = expression_as_slice(invocation)
    //     .map_err(|e| Either::Left(UnwrapInvocationExpressionError::ExpressionAtomic(e.expression)))?;
    // let (head, tail) = vec.split_first().ok_or_else(|| Either::Left(UnwrapInvocationExpressionError::NoFirstElement(invocation.clone().into())))?;
    // assert_expression_value(head, expected_head)
    //     .map_err(|e| Either::Left(UnwrapInvocationExpressionError::WrongHead(e)))?;
    let y: Vec<TblExpressionAtPath<'_, Expr1Inner, Expr1InnerPath>> = tail.to_vec();
    let x: Box<[TblExpressionAtPath<'a, Expr1Inner, Expr1InnerPath>; N]> = match y.try_into() {
        Ok(b) => b,
        Err(_) => {
            return Err(Either::Right(ExpressionLengthCheckError {
                expected_length: N,
                expression: invocation.clone().into(),
            }));
        }
    };
    Ok(x)
}
