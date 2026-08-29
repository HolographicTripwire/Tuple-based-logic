use crate::expressions::{
    TblExpressionLength,
    types::assigned::{
        OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath,
        compound::TblExpressionCompound, r#enum::TblExpressionEnum,
    },
};

#[derive(Clone)]
pub struct ExpressionLengthCheckError<Expr: TblExpression, Path> {
    pub expected_length: usize,
    pub expression: OwnedTblExpressionAtPath<Expr, Path>,
}
impl<Expr: TblExpression, Path> ExpressionLengthCheckError<Expr, Path> {
    pub fn get_actual_length(&self) -> TblExpressionLength {
        self.expression.obj.len()
    }
    pub fn into_expression(self) -> Expr {
        self.expression.obj
    }
}

/// Check that the provided [Expression](ExpressionInInference) has an length equal to expected_length, returning an error otherwise
pub fn assert_expression_length<'a, Expr: TblExpression, Path: Clone>(
    expr: &TblExpressionAtPath<'a, Expr, Path>,
    expected_length: usize,
) -> Result<(), ExpressionLengthCheckError<Expr, Path>> {
    match expr.obj.as_enum().as_ref() {
        TblExpressionEnum::Atom(_) => Err(ExpressionLengthCheckError {
            expected_length,
            expression: expr.clone().into(),
        }),
        TblExpressionEnum::Compound(compound) => {
            if compound.len() == expected_length {
                Ok(())
            } else {
                Err(ExpressionLengthCheckError {
                    expected_length,
                    expression: expr.clone().into(),
                })
            }
        }
    }
}
