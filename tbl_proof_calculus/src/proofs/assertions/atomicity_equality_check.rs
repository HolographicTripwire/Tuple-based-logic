use crate::expressions::types::assigned::{
    OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath, compound::TblExpressionCompound,
};

pub struct ExpressionAtomicityEqualityError<Expr: TblExpression, Path> {
    pub expressions: Box<[OwnedTblExpressionAtPath<Expr, Path>]>,
}
/// Check that the provided [Expressions](ExpressionInInference) have equal atomicity, returning an error otherwise
pub fn assert_expression_atomicity_equality<'a, Expr: TblExpression, Path: Clone>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>],
) -> Result<bool, ExpressionAtomicityEqualityError<Expr, Path>> {
    let mut iter = exprs.iter().map(|o| o.obj.is_atom());
    let first_atomicity = iter
        .next()
        .expect("Cannot check unitarity equality for zero expressions");
    for nth_atomicity in iter {
        if nth_atomicity != first_atomicity {
            return Err(ExpressionAtomicityEqualityError {
                expressions: exprs.into_iter().map(|x| (*x).clone().into()).collect(),
            });
        }
    }
    Ok(first_atomicity)
}

pub struct FixedLengthExpressionAtomicityEqualityError<const N: usize, Expr: TblExpression, Path> {
    pub expressions: [OwnedTblExpressionAtPath<Expr, Path>; N],
}
/// Check that the provided [Expressions](ExpressionInInference) have equal unitarity, returning an error otherwise
pub fn assert_fixed_length_expression_atomicity_equality<'a, const N: usize, C, Expr, Path>(
    exprs: &[&'a TblExpressionAtPath<'a, Expr, Path>; N],
) -> Result<bool, FixedLengthExpressionAtomicityEqualityError<N, Expr, Path>>
where
    Expr: TblExpression<EnumCompound = C>,
    C: TblExpressionCompound,
    Path: Clone,
{
    if N == 0 {
        panic!("Cannot check atomicity equality for zero expressions")
    }
    let mut output = [false; N]; // Initialize the output array
    for i in 0..N {
        output[i] = exprs[i].obj.is_atom();
        // Throw error if atomicities are not equal
        if output[i] != output[0] {
            return Err(FixedLengthExpressionAtomicityEqualityError {
                expressions: exprs.clone().map(|x| (*x).clone().into()),
            });
        }
    }
    Ok(output[0])
}
