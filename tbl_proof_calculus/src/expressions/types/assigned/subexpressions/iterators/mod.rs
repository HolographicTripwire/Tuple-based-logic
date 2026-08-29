use crate::expressions::types::assigned::{
    TblExpression, TblExpressionAtPath, atom::{TblExpressionAtom, TblExpressionAtomAtPath}, compound::TblExpressionCompound, r#enum::TblExpressionEnum,
};

pub mod depth_first;

trait TblExpressionIterator<'a, E: 'a + TblExpression>:
    Sized + Iterator<Item = &'a E>
{
    fn filter_atoms(self) -> impl Iterator<Item = TblExpressionAtom> {
        self.filter_map(|expr| match expr.as_enum().as_ref() {
            TblExpressionEnum::Atom(atom) => Some(*atom),
            TblExpressionEnum::Compound(_) => None,
        })
    }
}
impl<'a, E: 'a + TblExpression, I: Iterator<Item = &'a E>>
    TblExpressionIterator<'a, E> for I
{
}

trait TblExpressionAtPathIterator<'a, Expr: 'a + TblExpression, Path>:
    Sized + Iterator<Item = TblExpressionAtPath<'a, Expr, Path>>
{
    // fn filter_atoms(self) -> impl Iterator<Item = TblExpressionAtomAtPath<'a, Path>> {
    //     self.filter_map(|expr| match expr.obj.as_enum().as_ref() {
    //         TblExpressionEnum::Atom(atom) => Some(TblExpressionAtomAtPath {
    //             obj: atom,
    //             path: expr.path,
    //         }),
    //         TblExpressionEnum::Compound(_) => None,
    //     })
    // }
}
impl<'a, Expr: 'a + TblExpression, Path, I: Iterator<Item = TblExpressionAtPath<'a, Expr, Path>>>
    TblExpressionAtPathIterator<'a, Expr, Path> for I
{
}
