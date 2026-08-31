use crate::expressions::types::{
    assigned::atom::{TblExpressionAtom, TblExpressionAtomAtPath},
    unassigned::{
        UnassignedTblExpressionEnum, UnassignedTblExpressionAtPath,
        compound::UnassignedTblExpressionCompound,
        variable::{TblExpressionVariable, TblExpressionVariableAtPath},
    },
};

pub mod depth_first;

trait UnassignedTblExpressionIterator<'a, C: 'a + UnassignedTblExpressionCompound>:
    Sized + Iterator<Item = &'a UnassignedTblExpressionEnum<C>>
{
    fn filter_atoms(self) -> impl Iterator<Item = TblExpressionAtom> {
        self.filter_map(|expr| match expr {
            UnassignedTblExpressionEnum::Atom(atom) => Some(*atom),
            UnassignedTblExpressionEnum::Variable(_) => None,
            UnassignedTblExpressionEnum::Compound(_) => None,
        })
    }
    fn filter_variables(self) -> impl Iterator<Item = TblExpressionVariable> {
        self.filter_map(|expr| match expr {
            UnassignedTblExpressionEnum::Atom(_) => None,
            UnassignedTblExpressionEnum::Variable(variable) => Some(*variable),
            UnassignedTblExpressionEnum::Compound(_) => None,
        })
    }
    // fn filter_atoms_and_variables(self) -> impl Iterator<Item = AtomicTblExpression> { self.filter_map(|expr| match expr {
    //     UnassignedTblExpression::Atomic(atom) => Some(*atom),
    //     UnassignedTblExpression::Variable(_) => None,
    //     UnassignedTblExpression::Compound(_) => None,
    // })}
}
impl<
    'a,
    C: 'a + UnassignedTblExpressionCompound,
    I: Iterator<Item = &'a UnassignedTblExpressionEnum<C>>,
> UnassignedTblExpressionIterator<'a, C> for I
{
}

trait UnassignedTblExpressionAtPathIterator<'a, C: 'a + UnassignedTblExpressionCompound, Path>:
    Sized + Iterator<Item = UnassignedTblExpressionAtPath<'a, C, Path>>
{
    fn filter_atoms(self) -> impl Iterator<Item = TblExpressionAtomAtPath<'a, Path>> {
        self.filter_map(|expr| match expr.obj {
            UnassignedTblExpressionEnum::Atom(atom) => Some(TblExpressionAtomAtPath {
                obj: atom,
                path: expr.path,
            }),
            UnassignedTblExpressionEnum::Variable(_) => None,
            UnassignedTblExpressionEnum::Compound(_) => None,
        })
    }
    fn filter_variables(self) -> impl Iterator<Item = TblExpressionVariableAtPath<'a, Path>> {
        self.filter_map(|expr| match expr.obj {
            UnassignedTblExpressionEnum::Atom(atom) => None,
            UnassignedTblExpressionEnum::Variable(variable) => Some(TblExpressionVariableAtPath {
                obj: variable,
                path: expr.path,
            }),
            UnassignedTblExpressionEnum::Compound(_) => None,
        })
    }
}
impl<
    'a,
    C: 'a + UnassignedTblExpressionCompound,
    Path,
    I: Iterator<Item = UnassignedTblExpressionAtPath<'a, C, Path>>,
> UnassignedTblExpressionAtPathIterator<'a, C, Path> for I
{
}
