use crate::expressions::types::assigned::{
    OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath,
};

#[derive(Clone)]
pub struct ExpressionValueCheckError<Expr1: TblExpression, Path, Expr2: TblExpression> {
    pub expected_value: Expr2,
    pub expression: OwnedTblExpressionAtPath<Expr1, Path>,
}
impl<Expr1: TblExpression, Path, Expr2: TblExpression>
    ExpressionValueCheckError<Expr1, Path, Expr2>
{
    pub fn get_actual_value(&self) -> &Expr1 {
        &self.expression.obj
    }
    pub fn into_expression(self) -> Expr1 {
        self.expression.obj
    }
}

/// Check that the provided [Expression](ExpressionInInference) has an value equal to expected_value, returning an error otherwise
pub fn assert_expression_value<
    'a,
    Expr1: TblExpression + PartialEq<Expr2>,
    Expr1Path: Clone,
    Expr2: TblExpression,
>(
    expr: &TblExpressionAtPath<'a, Expr1, Expr1Path>,
    expected_value: &Expr2,
) -> Result<(), ExpressionValueCheckError<Expr1, Expr1Path, Expr2>> {
    if expr.obj == expected_value {
        Ok(())
    } else {
        Err(ExpressionValueCheckError {
            expected_value: expected_value.clone(),
            expression: expr.clone().into(),
        })
    }
}
