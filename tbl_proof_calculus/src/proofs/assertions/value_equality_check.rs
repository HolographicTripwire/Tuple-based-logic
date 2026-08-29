use crate::expressions::types::assigned::{
    OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath, atom::TblExpressionAtom,
    r#enum::TblExpressionEnum,
};

pub struct ExpressionValueEqualityError<Expr: TblExpression, Path> {
    pub expressions: Box<[OwnedTblExpressionAtPath<Expr, Path>]>,
}
/// Check that the provided [Expressions](OwnedExpressionInProof) have equal value, returning an error otherwise
pub fn assert_expression_value_equality<'a, Expr: TblExpression, Path: Clone>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>],
) -> Result<Expr, ExpressionValueEqualityError<Expr, Path>> {
    let mut iter = exprs.iter().map(|o| o.obj);
    let first_value = iter
        .next()
        .expect("Cannot check value equality for zero expressions");
    for nth_value in iter {
        if nth_value != first_value {
            return Err(ExpressionValueEqualityError {
                expressions: exprs.iter().map(|x| (*x).clone().into()).collect(),
            });
        }
    }
    Ok(first_value.clone())
}

pub struct FixedLengthExpressionValueEqualityError<const N: usize, Expr: TblExpression, Path> {
    pub expressions: [OwnedTblExpressionAtPath<Expr, Path>; N],
}
/// Check that the provided [Expressions](ExpressionInInference) have equal length, returning an error otherwise
pub fn assert_fixed_length_expression_value_equality<
    'a,
    const N: usize,
    Expr: TblExpression,
    Path: Clone,
>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>; N],
) -> Result<Expr, FixedLengthExpressionValueEqualityError<N, Expr, Path>> {
    if N == 0 {
        panic!("Cannot check value equality for zero expressions")
    }
    let mut output = [&TblExpressionEnum::Atom(TblExpressionAtom(0)); N]; // Initialize the output array
    for i in 1..N {
        // Throw error if atomicities are not equal
        if exprs[i].obj != exprs[0].obj {
            return Err(FixedLengthExpressionValueEqualityError {
                expressions: exprs.clone().map(|x| (*x).clone().into()),
            });
        }
    }
    Ok(exprs[0].obj.clone())
}
