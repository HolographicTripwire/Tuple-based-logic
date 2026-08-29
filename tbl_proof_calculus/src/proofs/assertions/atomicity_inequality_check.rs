use path_lib::obj_at_path::OwnedObjAtPath;

use crate::expressions::types::assigned::{
    TblExpression, TblExpressionAtPath,
    atom::OwnedTblExpressionAtomAtPath,
    compound::{OwnedTblExpressionCompoundAtPath, TblExpressionCompound},
    r#enum::TblExpressionEnum,
};

pub enum ExpressionAtomicityInequalityError<
    C1: TblExpressionCompound,
    C2: TblExpressionCompound,
    Path,
> {
    BothAtoms(
        OwnedTblExpressionAtomAtPath<Path>,
        OwnedTblExpressionAtomAtPath<Path>,
    ),
    BothCompounds(
        OwnedTblExpressionCompoundAtPath<C1, Path>,
        OwnedTblExpressionCompoundAtPath<C2, Path>,
    ),
}

/// Check that the provided [Expressions](ExpressionInInference) have inequal atomicity, returning an error otherwise
pub fn assert_expression_atomicity_inequality<
    'a,
    C1: TblExpressionCompound,
    Expr1: TblExpression<EnumCompound = C1>,
    C2: TblExpressionCompound,
    Expr2: TblExpression<EnumCompound = C2>,
    Path: Clone,
>(
    expr1: &TblExpressionAtPath<Expr1, Path>,
    expr2: &TblExpressionAtPath<Expr2, Path>,
) -> Result<(), ExpressionAtomicityInequalityError<C1, C2, Path>> {
    match (expr1.obj.as_enum().as_ref(), expr2.obj.as_enum().as_ref()) {
        (TblExpressionEnum::Atom(atom1), TblExpressionEnum::Atom(atom2)) => {
            Err(ExpressionAtomicityInequalityError::BothAtoms(
                OwnedObjAtPath {
                    obj: *atom1,
                    path: expr1.path.clone(),
                },
                OwnedObjAtPath {
                    obj: *atom2,
                    path: expr2.path.clone(),
                },
            ))
        }
        (TblExpressionEnum::Compound(compound1), TblExpressionEnum::Compound(compound2)) => {
            Err(ExpressionAtomicityInequalityError::BothCompounds(
                OwnedObjAtPath {
                    obj: compound1.clone(),
                    path: expr1.path.clone(),
                },
                OwnedObjAtPath {
                    obj: compound2.clone(),
                    path: expr2.path.clone(),
                },
            ))
        }
        _ => Ok(()),
    }
}
