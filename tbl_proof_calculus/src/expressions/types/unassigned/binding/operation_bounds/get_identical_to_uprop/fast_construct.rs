use std::collections::HashSet;

use crate::{
    expressions::types::{
        assigned::binding::bounds::{
            TblExpressionBoundAtomExactValue, TblExpressionBoundCompoundExactLength,
        },
        unassigned::{
            UnassignedTblExpressionEnum,
            binding::bounds::{
                UnassignedTblExpressionBoundVariableExactValue,
                UnassignedTblExpressionIdentityBound,
            },
            compound::UnassignedTblExpressionCompound,
            subexpressions::iterators::depth_first::counterclockwise::CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator,
        },
    },
    proof_calculus_derived::aliases::propositions::types::unassigned::UnassignedTblProposition,
};
use proof_calculus::{
    propositions::types::unassigned::binding::bounds::GetBoundsForUpropIdenticalToUprop,
    utils::collections::binding::{
        binders::{Binder, GetBinder},
        bounds::{GetBounds, UniqueGetBounds},
    },
};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct TblFastConstructGetBoundsForUexprIdenticalToUexpr(
    Box<[UnassignedTblExpressionIdentityBound]>,
);
pub type TblFastConstructGetBoundsForUpropIdenticalToUprop =
    TblFastConstructGetBoundsForUexprIdenticalToUexpr;

impl<B: GetBinder<UnassignedTblExpressionIdentityBound>> GetBounds<B>
    for TblFastConstructGetBoundsForUexprIdenticalToUexpr
{
    fn get_from<'binder>(&self, binder: &'binder B) -> HashSet<&'binder <B as Binder>::Value> {
        binder.get_intersection(self.0.iter())
    }
}
impl<B: GetBinder<UnassignedTblExpressionIdentityBound>> UniqueGetBounds<B>
    for TblFastConstructGetBoundsForUexprIdenticalToUexpr
{
}
impl<
    'prop,
    Prop: 'prop + UnassignedTblProposition,
    B: GetBinder<UnassignedTblExpressionIdentityBound>,
> GetBoundsForUpropIdenticalToUprop<'prop, Prop, B>
    for TblFastConstructGetBoundsForUexprIdenticalToUexpr
{
}
impl<'a, C: UnassignedTblExpressionCompound> From<&'a UnassignedTblExpressionEnum<C>>
    for TblFastConstructGetBoundsForUpropIdenticalToUprop
{
    fn from(expr: &'a UnassignedTblExpressionEnum<C>) -> Self {
        let bounds = CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator::new(expr)
            .map(|v| match v.into() {
                UnassignedTblExpressionEnum::Atom(atom) => {
                    TblExpressionBoundAtomExactValue::new(atom.path, *atom.obj).into()
                }
                UnassignedTblExpressionEnum::Variable(variable) => {
                    UnassignedTblExpressionBoundVariableExactValue::new(
                        variable.path,
                        *variable.obj,
                    )
                    .into()
                }
                UnassignedTblExpressionEnum::Compound(compound) => {
                    TblExpressionBoundCompoundExactLength::new(compound.path, compound.obj.len())
                        .into()
                }
            })
            .collect();
        Self(bounds)
    }
}

impl TblFastConstructGetBoundsForUexprIdenticalToUexpr {
    pub fn bounds(&self) -> &Box<[UnassignedTblExpressionIdentityBound]> {
        &self.0
    }
}
