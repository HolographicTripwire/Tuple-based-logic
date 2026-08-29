use itertools::Itertools;

use crate::expressions::types::assigned::{
    TblExpression, r#enum::{TblExpressionEnum, at_path::TblExpressionAtPathEnum}, subexpressions::{
        LocatedParentOfImmediateSubexpressions, TblSubexpressionInExpression,
        iterators::depth_first::{
            DepthFirstLocatedTblSubexpressionIterator, DepthFirstTblSubexpressionIterator,
        },
    },
};

pub struct CounterclockwiseDepthFirstTblSubexpressionIterator<'a, Expr: TblExpression>(
    DepthFirstTblSubexpressionIterator<'a, Expr, Vec<&'a Expr>, fn(&'a Expr) -> Vec<&'a Expr>>,
);
impl<'a, Expr: TblExpression> CounterclockwiseDepthFirstTblSubexpressionIterator<'a, Expr> {
    pub fn new(expr: &'a Expr) -> CounterclockwiseDepthFirstTblSubexpressionIterator<'a, Expr> {
        CounterclockwiseDepthFirstTblSubexpressionIterator(DepthFirstTblSubexpressionIterator::new(
            expr,
            Self::expansion_helper,
        ))
    }

    fn expansion_helper(expr: &'a Expr) -> Vec<&'a Expr> {
        if let TblExpressionEnum::Compound(compound) = expr.as_enum().as_ref() {
            let mut result = compound
                .get_immediate_subexpressions()
                .into_iter()
                .collect_vec();
            result.reverse();
            result
        } else {
            Vec::new()
        }
    }
}
impl<'a, E: TblExpression> Iterator for CounterclockwiseDepthFirstTblSubexpressionIterator<'a, E> {
    type Item = &'a E;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

pub struct CounterclockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E: TblExpression>(
    DepthFirstLocatedTblSubexpressionIterator<
        'a,
        E,
        Vec<TblSubexpressionInExpression<'a, E>>,
        fn(TblSubexpressionInExpression<'a, E>) -> Vec<TblSubexpressionInExpression<'a, E>>,
    >,
);
impl<'a, E: TblExpression> CounterclockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E> {
    pub fn new(expr: &'a E) -> CounterclockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E> {
        CounterclockwiseDepthFirstLocatedTblSubexpressionIterator(
            DepthFirstLocatedTblSubexpressionIterator::new(expr, Self::expansion_helper),
        )
    }

    fn expansion_helper(
        expr: TblSubexpressionInExpression<'a, E>,
    ) -> Vec<TblSubexpressionInExpression<'a, E>> {
        if let TblExpressionAtPathEnum::Compound(compound) = expr.into() {
            let mut result = compound
                .into_located_immediate_subexpressions()
                .into_iter()
                .collect_vec();
            result.reverse();
            result
        } else {
            Vec::new()
        }
    }
}
impl<'a, E: TblExpression> Iterator
    for CounterclockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E>
{
    type Item = TblSubexpressionInExpression<'a, E>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
