use crate::expressions::{
    TblExpressionLength,
    types::assigned::{
        OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath,
        compound::TblExpressionCompound,
    },
};

pub struct ExpressionLengthEqualityError<Expr: TblExpression, Path> {
    pub expressions: Box<[OwnedTblExpressionAtPath<Expr, Path>]>,
}
/// Check that the provided [Expressions](ExpressionInInference) have equal length, returning an error otherwise
// TODO: Investigate possibility of allowing multiple different types
pub fn assert_expression_length_equality<'a, Expr: TblExpression, Path: Clone>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>],
) -> Result<TblExpressionLength, ExpressionLengthEqualityError<Expr, Path>> {
    let mut iter = exprs.iter().map(|o| o.obj.len());
    let first_length = iter
        .next()
        .expect("Cannot check length equality for zero expressions");
    for nth_length in iter {
        if nth_length != first_length {
            return Err(ExpressionLengthEqualityError {
                expressions: exprs.into_iter().map(|x| (*x).clone().into()).collect(),
            });
        }
    }
    Ok(first_length)
}

pub struct FixedLengthExpressionLengthEqualityError<const N: usize, Expr: TblExpression, Path> {
    pub expressions: [OwnedTblExpressionAtPath<Expr, Path>; N],
}
/// Check that the provided [Expressions](ExpressionInInference) have equal length, returning an error otherwise
pub fn assert_fixed_length_expression_length_equality<
    'a,
    const N: usize,
    Expr: TblExpression,
    Path: Clone,
>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>; N],
) -> Result<TblExpressionLength, FixedLengthExpressionLengthEqualityError<N, Expr, Path>> {
    if N == 0 {
        panic!("Cannot check length equality for zero expressions")
    }
    let mut output = [TblExpressionLength::Unitary; N]; // Initialize the output array
    for i in 0..N {
        output[i] = exprs[i].obj.len();
        // Throw error if atomicities are not equal
        if output[i] != output[0] {
            return Err(FixedLengthExpressionLengthEqualityError {
                expressions: exprs.clone().map(|x| (*x).clone().into()),
            });
        }
    }
    Ok(output[0])
}
