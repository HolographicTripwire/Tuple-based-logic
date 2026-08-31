use proof_calculus::propositions::types::normalised_unassigned::NormalisedUnassignedProposition;

use crate::expressions::types::unassigned::{
    UnassignedTblExpressionEnum, compound::UnassignedTblExpressionCompound,
};

pub struct NormalisedUnassignedTblExpression<C: UnassignedTblExpressionCompound>(
    UnassignedTblExpressionEnum<C>,
);
pub type NormalisedUnassignedTblProposition<C: UnassignedTblExpressionCompound> =
    NormalisedUnassignedTblExpression<C>;

impl<C: UnassignedTblExpressionCompound> NormalisedUnassignedTblProposition<C> {
    fn new_unchecked(inner: UnassignedTblExpressionEnum<C>) -> Self {
        Self(inner)
    }
}
impl<C: UnassignedTblExpressionCompound> Into<UnassignedTblExpressionEnum<C>>
    for NormalisedUnassignedTblExpression<C>
{
    fn into(self) -> UnassignedTblExpressionEnum<C> {
        self.0
    }
}
impl<C: UnassignedTblExpressionCompound> NormalisedUnassignedProposition
    for NormalisedUnassignedTblProposition<C>
{
    type Inner = UnassignedTblExpressionEnum<C>;
    fn inner(&self) -> &Self::Inner {
        &self.0
    }
    fn into_inner(self) -> Self::Inner {
        self.0
    }
}
