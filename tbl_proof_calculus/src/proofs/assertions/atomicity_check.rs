use path_lib::obj_at_path::OwnedObjAtPath;

use crate::expressions::types::assigned::{
    TblExpression, TblExpressionAtPath,
    atom::OwnedTblExpressionAtomAtPath,
    compound::{OwnedTblExpressionCompoundAtPath, TblExpressionCompound},
    r#enum::TblExpressionEnum,
};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ExpressionCheckAtomicError<C: TblExpressionCompound, Path>(
    pub OwnedTblExpressionCompoundAtPath<C, Path>,
);
impl<P: TblExpressionCompound, Path> ExpressionCheckAtomicError<P, Path> {
    pub fn into_expression(self) -> TblExpressionEnum<P> {
        TblExpressionEnum::Compound(self.0.obj)
    }
}

pub fn assert_expression_atomic<
    'a,
    C: TblExpressionCompound,
    Expr: TblExpression<EnumCompound = C>,
    Path: Clone,
>(
    expr: &TblExpressionAtPath<'a, Expr, Path>,
) -> Result<(), ExpressionCheckAtomicError<C, Path>> {
    // Todo: consider whether there's a more efficient way to do the .as_enum().as_ref() part of this conversion, as well as other conversions with a similar structure
    if let TblExpressionEnum::Compound(c) = expr.obj.as_enum().as_ref() {
        Err(ExpressionCheckAtomicError(OwnedObjAtPath {
            obj: c.clone(),
            path: expr.path.clone(),
        }))
    } else {
        Ok(())
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ExpressionCheckInatomicError<Path>(pub OwnedTblExpressionAtomAtPath<Path>);
impl<Path> ExpressionCheckInatomicError<Path> {
    pub fn into_expression<C: TblExpressionCompound>(self) -> TblExpressionEnum<C> {
        TblExpressionEnum::Atom(self.0.obj)
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum ExpressionAtomicityCheckError<C: TblExpressionCompound, Path> {
    ExpectedCompoundFoundAtom(OwnedTblExpressionAtomAtPath<Path>),
    ExpectedAtomFoundCompound(OwnedTblExpressionCompoundAtPath<C, Path>),
}
impl<C: TblExpressionCompound, Path> ExpressionAtomicityCheckError<C, Path> {
    pub fn get_expected_atomicity(&self) -> bool {
        match self {
            ExpressionAtomicityCheckError::ExpectedCompoundFoundAtom(_) => true,
            ExpressionAtomicityCheckError::ExpectedAtomFoundCompound(_) => false,
        }
    }
    pub fn get_actual_atomicity(&self) -> bool {
        !self.get_expected_atomicity()
    }
    pub fn into_expression(self) -> TblExpressionEnum<C> {
        match self {
            ExpressionAtomicityCheckError::ExpectedCompoundFoundAtom(atom) => {
                TblExpressionEnum::Atom(atom.obj)
            }
            ExpressionAtomicityCheckError::ExpectedAtomFoundCompound(compound) => {
                TblExpressionEnum::Compound(compound.obj)
            }
        }
    }
}

/// Check that the provided [Expression](ExpressionInInference) has an atomicty equal to expected_atomicity, returning an error otherwise
pub fn assert_expression_atomicity<'a, C, Expr, Path>(
    expr: &TblExpressionAtPath<'a, Expr, Path>,
    expected_atomicity: bool,
) -> Result<(), ExpressionAtomicityCheckError<C, Path>>
where
    C: TblExpressionCompound,
    Expr: TblExpression<EnumCompound = C>,
    Path: Clone,
{
    match expr.obj.as_enum().as_ref() {
        TblExpressionEnum::Atom(atom) => {
            if expected_atomicity == true {
                Ok(())
            } else {
                Err(ExpressionAtomicityCheckError::ExpectedCompoundFoundAtom(
                    OwnedObjAtPath {
                        obj: *atom,
                        path: expr.path.clone(),
                    },
                ))
            }
        }
        TblExpressionEnum::Compound(compound) => {
            if expected_atomicity == false {
                Ok(())
            } else {
                Err(ExpressionAtomicityCheckError::ExpectedAtomFoundCompound(
                    OwnedObjAtPath {
                        obj: compound.clone(),
                        path: expr.path.clone(),
                    },
                ))
            }
        }
    }
}
