use itertools::Itertools;

use crate::expressions::types::assigned::{
    TblExpression, r#enum::{TblExpressionEnum, at_path::TblExpressionAtPathEnum}, subexpressions::{
        LocatedParentOfImmediateSubexpressions, TblSubexpressionInExpression,
        iterators::depth_first::{
            DepthFirstLocatedTblSubexpressionIterator, DepthFirstTblSubexpressionIterator,
        },
    },
};

pub struct ClockwiseDepthFirstTblSubexpressionIterator<'a, E: TblExpression>(
    DepthFirstTblSubexpressionIterator<'a, E, Vec<&'a E>, fn(&'a E) -> Vec<&'a E>>,
);
impl<'a, E: TblExpression> ClockwiseDepthFirstTblSubexpressionIterator<'a, E> {
    pub fn new(expr: &'a E) -> ClockwiseDepthFirstTblSubexpressionIterator<'a, E> {
        ClockwiseDepthFirstTblSubexpressionIterator(DepthFirstTblSubexpressionIterator::new(
            expr,
            Self::expansion_helper,
        ))
    }

    fn expansion_helper(expr: &'a E) -> Vec<&'a E> {
        if let TblExpressionEnum::Compound(compound) = expr.as_enum().as_ref() {
            compound
                .get_immediate_subexpressions()
                .into_iter()
                .collect_vec()
        } else {
            Vec::new()
        }
    }
}
impl<'a, E: TblExpression> Iterator for ClockwiseDepthFirstTblSubexpressionIterator<'a, E> {
    type Item = &'a E;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

pub struct ClockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E: TblExpression>(
    DepthFirstLocatedTblSubexpressionIterator<
        'a,
        E,
        Vec<TblSubexpressionInExpression<'a, E>>,
        fn(TblSubexpressionInExpression<'a, E>) -> Vec<TblSubexpressionInExpression<'a, E>>,
    >,
);
impl<'a, E: TblExpression> ClockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E> {
    pub fn new(expr: &'a E) -> ClockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E> {
        ClockwiseDepthFirstLocatedTblSubexpressionIterator(
            DepthFirstLocatedTblSubexpressionIterator::new(expr, Self::expansion_helper),
        )
    }

    fn expansion_helper(
        expr: TblSubexpressionInExpression<'a, E>,
    ) -> Vec<TblSubexpressionInExpression<'a, E>> {
        if let TblExpressionAtPathEnum::Compound(compound) = expr.into() {
            compound
                .into_located_immediate_subexpressions()
                .into_iter()
                .collect_vec()
        } else {
            Vec::new()
        }
    }
}
impl<'a, E: TblExpression> Iterator for ClockwiseDepthFirstLocatedTblSubexpressionIterator<'a, E> {
    type Item = TblSubexpressionInExpression<'a, E>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
