use std::borrow::Cow;

use crate::expressions::types::{assigned::atom::TblExpressionAtom, unassigned::{UnassignedTblExpression, compound::UnassignedTblExpressionCompound, variable::TblExpressionVariable}};

mod at_path;


#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum UnassignedTblExpressionEnum<C: UnassignedTblExpressionCompound> {
    Atom(TblExpressionAtom),
    Variable(TblExpressionVariable),
    Compound(C),
}

impl <C: UnassignedTblExpressionCompound> UnassignedTblExpression for UnassignedTblExpressionEnum<C> {
    type EnumCompound = C;
    fn as_enum(&self) -> Cow<UnassignedTblExpressionEnum<Self::EnumCompound>> {
        Cow::Borrowed(&self)
    }
}
