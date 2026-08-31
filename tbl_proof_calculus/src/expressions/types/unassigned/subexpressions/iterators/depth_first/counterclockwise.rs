use itertools::Itertools;

use crate::expressions::types::unassigned::{
    UnassignedTblExpressionEnum,
    compound::UnassignedTblExpressionCompound,
    subexpressions::{
        UnassignedTblSubexpressionInExpression,
        immediate::LocatedParentOfImmediateUnassignedSubexpressions,
        iterators::depth_first::{
            DepthFirstLocatedUnassignedTblSubexpressionIterator,
            DepthFirstUnassignedTblSubexpressionIterator,
        },
    },
};

pub struct CounterclockwiseDepthFirstUnassignedTblSubexpressionIterator<
    'a,
    C: UnassignedTblExpressionCompound,
>(
    DepthFirstUnassignedTblSubexpressionIterator<
        'a,
        C,
        Vec<&'a UnassignedTblExpressionEnum<C>>,
        fn(&'a UnassignedTblExpressionEnum<C>) -> Vec<&'a UnassignedTblExpressionEnum<C>>,
    >,
);
impl<'a, C: UnassignedTblExpressionCompound>
    CounterclockwiseDepthFirstUnassignedTblSubexpressionIterator<'a, C>
{
    pub fn new(
        expr: &'a UnassignedTblExpressionEnum<C>,
    ) -> CounterclockwiseDepthFirstUnassignedTblSubexpressionIterator<'a, C> {
        CounterclockwiseDepthFirstUnassignedTblSubexpressionIterator(
            DepthFirstUnassignedTblSubexpressionIterator::new(expr, Self::expansion_helper),
        )
    }

    fn expansion_helper(
        expr: &'a UnassignedTblExpressionEnum<C>,
    ) -> Vec<&'a UnassignedTblExpressionEnum<C>> {
        if let UnassignedTblExpressionEnum::Compound(compound) = expr {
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
impl<'a, C: UnassignedTblExpressionCompound> Iterator
    for CounterclockwiseDepthFirstUnassignedTblSubexpressionIterator<'a, C>
{
    type Item = &'a UnassignedTblExpressionEnum<C>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

pub struct CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<
    'a,
    C: UnassignedTblExpressionCompound,
>(
    DepthFirstLocatedUnassignedTblSubexpressionIterator<
        'a,
        C,
        Vec<UnassignedTblSubexpressionInExpression<'a, C>>,
        fn(
            UnassignedTblSubexpressionInExpression<'a, C>,
        ) -> Vec<UnassignedTblSubexpressionInExpression<'a, C>>,
    >,
);
impl<'a, C: UnassignedTblExpressionCompound>
    CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C>
{
    pub fn new(
        expr: &'a UnassignedTblExpressionEnum<C>,
    ) -> CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C> {
        CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator(
            DepthFirstLocatedUnassignedTblSubexpressionIterator::new(expr, Self::expansion_helper),
        )
    }

    fn expansion_helper(
        expr: UnassignedTblSubexpressionInExpression<'a, C>,
    ) -> Vec<UnassignedTblSubexpressionInExpression<'a, C>> {
        if let UnassignedTblExpressionEnum::Compound(compound) = expr.into() {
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
impl<'a, C: UnassignedTblExpressionCompound> Iterator
    for CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C>
{
    type Item = UnassignedTblSubexpressionInExpression<'a, C>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
