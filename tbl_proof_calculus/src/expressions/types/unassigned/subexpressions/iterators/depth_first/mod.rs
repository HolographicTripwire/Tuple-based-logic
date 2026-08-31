use path_lib::iterators::depth_first::{
    DepthFirstLocatedObjAtPathIterator, DepthFirstObjAtPathIterator,
};

use crate::expressions::{
    paths::TblSubexpressionInExpressionPath,
    types::unassigned::{
        UnassignedTblExpressionEnum, compound::UnassignedTblExpressionCompound,
        subexpressions::UnassignedTblSubexpressionInExpression,
    },
};

pub mod clockwise;
pub mod counterclockwise;

pub struct DepthFirstUnassignedTblSubexpressionIterator<
    'a,
    C: UnassignedTblExpressionCompound,
    I: IntoIterator<Item = &'a UnassignedTblExpressionEnum<C>>,
    F: Fn(&'a UnassignedTblExpressionEnum<C>) -> I,
>(DepthFirstObjAtPathIterator<'a, UnassignedTblExpressionEnum<C>, I, F>);
impl<
    'a,
    C: UnassignedTblExpressionCompound,
    I: IntoIterator<Item = &'a UnassignedTblExpressionEnum<C>>,
    F: Fn(&'a UnassignedTblExpressionEnum<C>) -> I,
> DepthFirstUnassignedTblSubexpressionIterator<'a, C, I, F>
{
    pub fn new(expr: &'a UnassignedTblExpressionEnum<C>, expander: F) -> Self {
        Self(DepthFirstObjAtPathIterator::new(expr, expander))
    }
}
impl<
    'a,
    C: UnassignedTblExpressionCompound,
    I: IntoIterator<Item = &'a UnassignedTblExpressionEnum<C>>,
    F: Fn(&'a UnassignedTblExpressionEnum<C>) -> I,
> Iterator for DepthFirstUnassignedTblSubexpressionIterator<'a, C, I, F>
{
    type Item = &'a UnassignedTblExpressionEnum<C>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

pub struct DepthFirstLocatedUnassignedTblSubexpressionIterator<
    'a,
    C: UnassignedTblExpressionCompound,
    I: IntoIterator<Item = UnassignedTblSubexpressionInExpression<'a, C>>,
    F: Fn(UnassignedTblSubexpressionInExpression<'a, C>) -> I,
>(
    DepthFirstLocatedObjAtPathIterator<
        'a,
        UnassignedTblExpressionEnum<C>,
        TblSubexpressionInExpressionPath,
        I,
        F,
    >,
);
impl<
    'a,
    C: UnassignedTblExpressionCompound,
    I: IntoIterator<Item = UnassignedTblSubexpressionInExpression<'a, C>>,
    F: Fn(UnassignedTblSubexpressionInExpression<'a, C>) -> I,
> DepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C, I, F>
{
    pub fn new(expr: &'a UnassignedTblExpressionEnum<C>, expander: F) -> Self {
        Self(DepthFirstLocatedObjAtPathIterator::new(
            UnassignedTblSubexpressionInExpression {
                obj: expr,
                path: TblSubexpressionInExpressionPath::default(),
            },
            expander,
        ))
    }
}
impl<
    'a,
    C: UnassignedTblExpressionCompound,
    I: IntoIterator<Item = UnassignedTblSubexpressionInExpression<'a, C>>,
    F: Fn(UnassignedTblSubexpressionInExpression<'a, C>) -> I,
> Iterator for DepthFirstLocatedUnassignedTblSubexpressionIterator<'a, C, I, F>
{
    type Item = UnassignedTblSubexpressionInExpression<'a, C>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
