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

pub struct ClockwiseDepthFirstUnassignedTblSubexpressionIterator<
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
    ClockwiseDepthFirstUnassignedTblSubexpressionIterator<'a, C>
{
    pub fn new(
        expr: &'a UnassignedTblExpressionEnum<C>,
    ) -> ClockwiseDepthFirstUnassignedTblSubexpressionIterator<'a, C> {
        ClockwiseDepthFirstUnassignedTblSubexpressionIterator(
            DepthFirstUnassignedTblSubexpressionIterator::new(expr, Self::expansion_helper),
        )
    }

    fn expansion_helper(
        expr: &'a UnassignedTblExpressionEnum<C>,
    ) -> Vec<&'a UnassignedTblExpressionEnum<C>> {
        if let UnassignedTblExpressionEnum::Compound(compound) = expr {
            compound
                .get_immediate_subexpressions()
                .into_iter()
                .collect_vec()
        } else {
            Vec::new()
        }
    }
}
impl<'a, C: UnassignedTblExpressionCompound> Iterator
    for ClockwiseDepthFirstUnassignedTblSubexpressionIterator<'a, C>
{
    type Item = &'a UnassignedTblExpressionEnum<C>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

pub struct ClockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<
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
    ClockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C>
{
    pub fn new(
        expr: &'a UnassignedTblExpressionEnum<C>,
    ) -> ClockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C> {
        ClockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator(
            DepthFirstLocatedUnassignedTblSubexpressionIterator::new(expr, Self::expansion_helper),
        )
    }

    fn expansion_helper(
        expr: UnassignedTblSubexpressionInExpression<'a, C>,
    ) -> Vec<UnassignedTblSubexpressionInExpression<'a, C>> {
        if let UnassignedTblExpressionEnum::Compound(compound) = expr.into() {
            compound
                .into_located_immediate_subexpressions()
                .into_iter()
                .collect_vec()
        } else {
            Vec::new()
        }
    }
}
impl<'a, C: UnassignedTblExpressionCompound> Iterator
    for ClockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C>
{
    type Item = UnassignedTblSubexpressionInExpression<'a, C>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
