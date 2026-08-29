use path_lib::iterators::depth_first::{
    DepthFirstLocatedObjAtPathIterator, DepthFirstObjAtPathIterator,
};

use crate::expressions::types::assigned::{
    TblExpression,
    subexpressions::{TblSubexpressionInExpression, TblSubexpressionInExpressionPath},
};

pub mod clockwise;
pub mod counterclockwise;

pub struct DepthFirstTblSubexpressionIterator<
    'a,
    E: TblExpression,
    I: IntoIterator<Item = &'a E>,
    F: Fn(&'a E) -> I,
>(DepthFirstObjAtPathIterator<'a, E, I, F>);
impl<'a, E: TblExpression, I: IntoIterator<Item = &'a E>, F: Fn(&'a E) -> I>
    DepthFirstTblSubexpressionIterator<'a, E, I, F>
{
    pub fn new(expr: &'a E, expander: F) -> Self {
        Self(DepthFirstObjAtPathIterator::new(expr, expander))
    }
}
impl<'a, E: TblExpression, I: IntoIterator<Item = &'a E>, F: Fn(&'a E) -> I> Iterator
    for DepthFirstTblSubexpressionIterator<'a, E, I, F>
{
    type Item = &'a E;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

pub struct DepthFirstLocatedTblSubexpressionIterator<
    'a,
    E: TblExpression,
    I: IntoIterator<Item = TblSubexpressionInExpression<'a, E>>,
    F: Fn(TblSubexpressionInExpression<'a, E>) -> I,
>(DepthFirstLocatedObjAtPathIterator<'a, E, TblSubexpressionInExpressionPath, I, F>);
impl<
    'a,
    E: TblExpression,
    I: IntoIterator<Item = TblSubexpressionInExpression<'a, E>>,
    F: Fn(TblSubexpressionInExpression<'a, E>) -> I,
> DepthFirstLocatedTblSubexpressionIterator<'a, E, I, F>
{
    pub fn new(expr: &'a E, expander: F) -> Self {
        Self(DepthFirstLocatedObjAtPathIterator::new(
            TblSubexpressionInExpression {
                obj: expr,
                path: TblSubexpressionInExpressionPath::default(),
            },
            expander,
        ))
    }
}
impl<
    'a,
    E: TblExpression,
    I: IntoIterator<Item = TblSubexpressionInExpression<'a, E>>,
    F: Fn(TblSubexpressionInExpression<'a, E>) -> I,
> Iterator for DepthFirstLocatedTblSubexpressionIterator<'a, E, I, F>
{
    type Item = TblSubexpressionInExpression<'a, E>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
