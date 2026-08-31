use std::borrow::Cow;

use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};

use crate::expressions::{
    TblExpressionLength,
    paths::TblSubexpressionInExpressionPath,
    types::assigned::{
        atom::TblExpressionAtom, compound::TblExpressionCompound, r#enum::TblExpressionEnum,
        subexpressions::ParentOfImmediateSubexpressions,
    },
};

pub mod atom;
pub mod binding;
pub mod collections;
pub mod compound;
pub mod r#enum;
pub mod subexpressions;

pub type TblExpressionAtPath<'a, Expr: TblExpression, Path> = ObjAtPath<'a, Expr, Path>;
pub type OwnedTblExpressionAtPath<Expr: TblExpression, Path> = OwnedObjAtPath<Expr, Path>;

//type RefTblExpression<'a> = TblExpression<RefCompoundTblExpression<'a>>;
// pub type BoxTblExpression = TblExpression<BoxTblExpressionCompound>;
// pub type RcTblExpression = TblExpression<RcTblExpressionCompound>;
// pub type ArcTblExpression = TblExpression<ArcTblExpressionCompound>;

pub trait TblExpression: Clone + PartialEq + Eq {
    type EnumCompound: TblExpressionCompound;
    fn as_enum(&self) -> Cow<TblExpressionEnum<Self::EnumCompound>>;
    // If this expression is a Tuple, get its subexpressions. Otherwise throw an error
    fn as_slice(&self) -> Result<&[<Self::EnumCompound as TblExpressionCompound>::InnerExpr], ()> {
        match self.as_enum().as_ref() {
            TblExpressionEnum::Atom(_) => Err(()),
            TblExpressionEnum::Compound(proposition_exprs) => Ok(proposition_exprs.as_slice()),
        }
    }
    // /// If this expression is a Tuple, get its expressions. Otherwise throw an error
    // pub fn as_vec<'a>(&'a self) -> Result<&'a C,()> {
    //     match self {
    //         TblExpression::Atomic(_) => Err(()),
    //         TblExpression::Compound(proposition_exprs) => Ok(proposition_exprs),
    //     }
    // }
    
    fn is_atom(&self) -> bool {
        if let TblExpressionEnum::Atom(_) = self.as_enum().as_ref() {
            true
        } else {
            false
        }
    }
    fn is_compound(&self) -> bool {
        if let TblExpressionEnum::Compound(_) = self.as_enum().as_ref() {
            true
        } else {
            false
        }
    }
    fn len(&self) -> TblExpressionLength {
        match self.as_enum().as_ref() {
            TblExpressionEnum::Atom(_) => TblExpressionLength::Unitary,
            TblExpressionEnum::Compound(expressions) => {
                TblExpressionLength::Compound(expressions.len())
            }
        }
    }
}
// Dyn-compatible tbl expression
pub trait DynTblExpression {
    fn is_atom(&self) -> bool;
    fn is_compound(&self) -> bool;
    fn len(&self) -> TblExpressionLength;
}
impl<Expr: TblExpression> DynTblExpression for Expr {
    fn is_atom(&self) -> bool {
        <Self as TblExpression>::is_atom(&self)
    }
    fn is_compound(&self) -> bool {
        <Self as TblExpression>::is_compound(&self)
    }
    fn len(&self) -> TblExpressionLength {
        <Self as TblExpression>::len(&self)
    }
}

// A TblExpression whose whose children are of the same type as itself
pub trait HomogenousTblExpression:
    Sized + TblExpression + ParentOfImmediateSubexpressions<Self>
{
    fn get_subexpressions_helper<'a>(
        &'a self,
        path: &TblSubexpressionInExpressionPath,
        index: usize,
    ) -> Result<&'a Self, ()> {
        let immediate_path = path.0.get(index).ok_or(())?;
        let inner = self.get_immediate_subexpression(immediate_path)?;
        if index == path.0.len() {
            Ok(inner)
        } else {
            inner.get_subexpressions_helper(path, index + 1)
        }
    }
}
impl<Expr> HomogenousTblExpression for Expr where
    Expr: Sized + TblExpression + ParentOfImmediateSubexpressions<Self>
{
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum AtomOrCompoundLength {
    Atom(TblExpressionAtom),
    CompoundLength(usize),
}
// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn test_as_atom_on_atom() {
//         for i in 0..10 {
//             let atomic_expr = TblExpression::from(AtomicTblExpression(i));
//             assert_eq!(atomic_expr.as_atom(), Ok(AtomicTblExpression(i)));
//         }
//     }

//     #[test]
//     fn test_as_atom_on_tuple() {
//         for i in 0..10 {
//             let atomic_expr = TblExpression::from(vec![TblExpression::from(AtomicTblExpression(i))]);
//             assert_eq!(atomic_expr.as_atom(), Err(()));
//         }
//     }

//     #[test]
//     fn test_as_tuple_on_atom() {
//         for i in 0..10 {
//             let atomic_expr = TblExpression::Atomic(AtomicTblExpression(i));
//             assert_eq!(atomic_expr.as_vec(), Err(()));
//         }
//     }

//     #[test]
//     fn test_as_tuple_on_tuple() {
//         for i in 0..10 {
//             let atomic_expr = TblExpression::from(vec![TblExpression::from(AtomicTblExpression(i))]);
//             assert_eq!(atomic_expr.as_vec(), Ok(&CompoundTblExpression::from(vec![TblExpression::from(AtomicTblExpression(i))])));
//         }
//     }

//     #[test]
//     fn test_as_slice_on_atom() {
//         for i in 0..10 {
//             let atomic_expr = TblExpression::Atomic(AtomicTblExpression(i));
//             assert_eq!(atomic_expr.as_slice(), Err(()));
//         }
//     }

//     #[test]
//     fn test_as_slice_on_tuple() {
//         for i in 0..10 {
//             let atomic_expr = TblExpression::from(vec![TblExpression::from(AtomicTblExpression(i))]);
//             assert_eq!(atomic_expr.as_slice(), Ok(vec![TblExpression::from(AtomicTblExpression(i))].as_slice()));
//         }
//     }
// }
