use std::borrow::Cow;

use path_lib::obj_at_path::{ObjAtPath, OwnedObjAtPath};

use crate::expressions::{
    TblExpressionLength, paths::{
        TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
    }, types::{
        assigned::{TblExpression, atom::TblExpressionAtom}, unassigned::{
            compound::{
                UnassignedTblExpressionCompound, arc::UnassignedArcCompoundTblExpression,
                r#box::UnassignedBoxCompoundTblExpression, rc::UnassignedRcCompoundTblExpression,
            }, r#enum::UnassignedTblExpressionEnum, subexpressions::{
                ParentOfUnassignedSubexpressions, UnassignedTblSubexpressionInExpression,
                immediate::ParentOfImmediateUnassignedSubexpressions,
                iterators::depth_first::counterclockwise::{
                    CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator,
                    CounterclockwiseDepthFirstUnassignedTblSubexpressionIterator,
                },
            }, variable::TblExpressionVariable,
        },
    },
};

pub mod r#enum;
pub mod binding;
pub mod compound;
pub mod subexpressions;
pub mod variable;

pub type BoxUnassignedTblExpression = UnassignedTblExpressionEnum<UnassignedBoxCompoundTblExpression>;
pub type RcUnassignedTblExpression = UnassignedTblExpressionEnum<UnassignedRcCompoundTblExpression>;
pub type ArcUnassignedTblExpression = UnassignedTblExpressionEnum<UnassignedArcCompoundTblExpression>;

pub type UnassignedTblExpressionAtPath<'a, C: UnassignedTblExpressionCompound, Path> =
    ObjAtPath<'a, UnassignedTblExpressionEnum<C>, Path>;
pub type BoxUnassignedTblExpressionAtPath<'a, Path> =
    UnassignedTblExpressionAtPath<'a, UnassignedBoxCompoundTblExpression, Path>;
pub type RcUnassignedTblExpressionAtPath<'a, Path> =
    UnassignedTblExpressionAtPath<'a, UnassignedRcCompoundTblExpression, Path>;
pub type ArcUnassignedTblExpressionAtPath<'a, Path> =
    UnassignedTblExpressionAtPath<'a, UnassignedArcCompoundTblExpression, Path>;

pub type OwnedUnassignedTblExpressionAtPath<C: UnassignedTblExpressionCompound, Path> =
    OwnedObjAtPath<UnassignedTblExpressionEnum<C>, Path>;
pub type OwnedBoxUnassignedTblExpressionAtPath<Path> =
    OwnedUnassignedTblExpressionAtPath<UnassignedBoxCompoundTblExpression, Path>;
pub type OwnedRcUnassignedTblExpressionAtPath<Path> =
    OwnedUnassignedTblExpressionAtPath<UnassignedRcCompoundTblExpression, Path>;
pub type OwnedArcUnassignedTblExpressionAtPath<Path> =
    OwnedUnassignedTblExpressionAtPath<UnassignedArcCompoundTblExpression, Path>;

pub trait UnassignedTblExpression: Eq {
    type EnumCompound: UnassignedTblExpressionCompound;
    fn as_enum(&self) -> Cow<UnassignedTblExpressionEnum<Self::EnumCompound>>;
    /// If this expression is a Tuple, get its subexpressions. Otherwise throw an error
    fn as_slice(&self) -> Result<&[<Self::EnumCompound as UnassignedTblExpressionCompound>::InnerExpr], ()> {
        match self.as_enum().as_ref() {
            UnassignedTblExpressionEnum::Compound(proposition_exprs) => Ok(proposition_exprs.as_slice()),
            _ => Err(())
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
        if let UnassignedTblExpressionEnum::Atom(_) = self.as_enum().as_ref() {
            true
        } else {
            false
        }
    }
    fn is_compound(&self) -> bool {
        if let UnassignedTblExpressionEnum::Compound(_) = self.as_enum().as_ref() {
            true
        } else {
            false
        }
    }
    fn is_variable(&self) -> bool {
        if let UnassignedTblExpressionEnum::Variable(_) = self.as_enum().as_ref() {
            true
        } else {
            false
        }
    }

    fn len(&self) -> TblExpressionLength {
        if let UnassignedTblExpressionEnum::Compound(compound) = self.as_enum().as_ref() {
            TblExpressionLength::Compound(compound.len())
        } else {
            TblExpressionLength::Unitary
        }
    }

    fn replace(
        &self,
        to_replace: &UnassignedTblExpressionEnum<C>,
        replace_with: &UnassignedTblExpressionEnum<C>,
    ) -> Self {
        if self == to_replace {
            replace_with.clone()
        } else if let UnassignedTblExpressionEnum::Compound(compound) = self {
            UnassignedTblExpressionEnum::Compound(compound.replace(to_replace, replace_with))
        } else {
            self.clone()
        }
    }


    fn get_subexpressions_helper(
        &self,
        path: &TblSubexpressionInExpressionPath,
        index: usize,
    ) -> Result<&UnassignedTblExpressionEnum<C>, ()> {
        let immediate_path = path.0.get(index).ok_or(())?;
        let inner = self.get_immediate_subexpression(immediate_path)?;
        if index == path.0.len() {
            Ok(inner)
        } else {
            inner.get_subexpressions_helper(path, index + 1)
        }
    }
}

impl<C: UnassignedTblExpressionCompound> TryInto<TblExpressionAtom> for UnassignedTblExpressionEnum<C> {
    type Error = ();
    fn try_into(self) -> Result<TblExpressionAtom, Self::Error> {
        match self {
            UnassignedTblExpressionEnum::Atom(atom) => Ok(atom),
            _ => Err(()),
        }
    }
}
// impl <C: CompoundTblExpression> TryInto<C> for TblExpression<C> {
//     type Error = ();
//     fn try_into(self) -> Result<C, Self::Error> { match self {
//         TblExpression::Atomic(_) => Err(()),
//         TblExpression::Compound(compound) => Ok(compound),
//     }}
// }

impl<C: UnassignedTblExpressionCompound> ParentOfImmediateUnassignedSubexpressions<C>
    for UnassignedTblExpressionEnum<C>
{
    fn get_immediate_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = ImmediateTblSubexpressionInExpressionPath> {
        match self {
            UnassignedTblExpressionEnum::Compound(compound) => compound
                .get_immediate_subexpression_paths()
                .into_iter()
                .collect(),
            _ => Box::from_iter([]),
        }
    }
    fn get_immediate_subexpression(
        &self,
        path: &ImmediateTblSubexpressionInExpressionPath,
    ) -> Result<&UnassignedTblExpressionEnum<C>, ()> {
        match self {
            UnassignedTblExpressionEnum::Compound(c) => c.get_immediate_subexpression(path),
            _ => Err(()),
        }
    }
}
impl<C: UnassignedTblExpressionCompound> ParentOfUnassignedSubexpressions<C>
    for UnassignedTblExpressionEnum<C>
{
    fn get_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = TblSubexpressionInExpressionPath> {
        self.get_located_subexpressions()
            .into_iter()
            .map(|expr| expr.path)
    }
    fn get_subexpression(
        &self,
        path: &TblSubexpressionInExpressionPath,
    ) -> Result<&UnassignedTblExpressionEnum<C>, ()> {
        self.get_subexpressions_helper(path, 0)
    }

    fn get_subexpressions<'a>(&'a self) -> impl IntoIterator<Item = &'a UnassignedTblExpressionEnum<C>>
    where
        UnassignedTblExpressionEnum<C>: 'a,
    {
        CounterclockwiseDepthFirstUnassignedTblSubexpressionIterator::new(self)
    }
    fn get_located_subexpressions<'a>(
        &'a self,
    ) -> impl IntoIterator<Item = UnassignedTblSubexpressionInExpression<'a, C>>
    where
        UnassignedTblExpressionEnum<C>: 'a,
    {
        CounterclockwiseDepthFirstLocatedUnassignedTblSubexpressionIterator::new(self)
    }
}

mod from {
    use std::{rc::Rc, sync::Arc};

    use crate::expressions::types::{
        assigned::{TblExpression, atom::TblExpressionAtom, compound::TblExpressionCompound},
        unassigned::{
            UnassignedTblExpressionEnum, compound::UnassignedTblExpressionCompound,
            variable::TblExpressionVariable,
        },
    };

    impl<Expr: TblExpression, UC: for<'a> From<&'a Expr> + UnassignedTblExpressionCompound>
        From<&Expr> for UnassignedTblExpressionEnum<UC>
    {
        fn from(value: &Expr) -> Self {
            match value {
                TblExpression::Atom(atom) => UnassignedTblExpressionEnum::Atom(*atom),
                TblExpression::Compound(compound) => {
                    UnassignedTblExpressionEnum::Compound(compound.into())
                }
            }
        }
    }
    impl<Expr: TblExpressionCompound, UC: UnassignedTblExpressionCompound> TryInto<Expr>
        for &UnassignedTblExpressionEnum<UC>
    where
        for<'a> &'a UC: TryInto<Expr, Error = TblExpressionVariable>,
    {
        type Error = TblExpressionVariable;
        fn try_into(self) -> Result<Expr, Self::Error> {
            match self {
                UnassignedTblExpressionEnum::Atom(atom) => Ok(TblExpression::Atom(*atom)),
                UnassignedTblExpressionEnum::Compound(compound) => {
                    Ok(TblExpression::Compound(compound.try_into()?))
                }
                UnassignedTblExpressionEnum::Variable(variable) => Err(*variable),
            }
        }
    }
    impl<
        C1: UnassignedTblExpressionCompound,
        C2: UnassignedTblExpressionCompound + for<'a> From<&'a C1>,
    > From<&UnassignedTblExpressionEnum<C1>> for UnassignedTblExpressionEnum<C2>
    {
        fn from(value: &UnassignedTblExpressionEnum<C1>) -> Self {
            match value {
                UnassignedTblExpressionEnum::Atom(atom) => UnassignedTblExpressionEnum::Atom(*atom),
                UnassignedTblExpressionEnum::Variable(variable) => {
                    UnassignedTblExpressionEnum::Variable(*variable)
                }
                UnassignedTblExpressionEnum::Compound(compound) => {
                    UnassignedTblExpressionEnum::Compound(compound.into())
                }
            }
        }
    }

    impl<UC: UnassignedTblExpressionCompound> From<TblExpressionAtom> for UnassignedTblExpressionEnum<UC> {
        fn from(id: TblExpressionAtom) -> Self {
            Self::Atom(id)
        }
    }
    impl<UC: UnassignedTblExpressionCompound> From<u16> for UnassignedTblExpressionEnum<UC> {
        fn from(id: u16) -> Self {
            TblExpressionAtom(id).into()
        }
    }
    impl<Uc: UnassignedTblExpressionCompound> From<Uc> for UnassignedTblExpressionEnum<Uc> {
        fn from(expr: Uc) -> Self {
            Self::Compound(expr)
        }
    }
    impl<const N: usize, C: UnassignedTblExpressionCompound> From<[Self; N]>
        for UnassignedTblExpressionEnum<C>
    where
        C: From<[Self; N]>,
    {
        fn from(exprs: [Self; N]) -> Self {
            C::from(exprs).into()
        }
    }
    impl<UC: UnassignedTblExpressionCompound> From<Box<[Self]>> for UnassignedTblExpressionEnum<UC>
    where
        UC: From<Box<[Self]>>,
    {
        fn from(exprs: Box<[Self]>) -> Self {
            UC::from(exprs).into()
        }
    }
    impl<UC: UnassignedTblExpressionCompound> From<Rc<[Self]>> for UnassignedTblExpressionEnum<UC>
    where
        UC: From<Rc<[Self]>>,
    {
        fn from(exprs: Rc<[Self]>) -> Self {
            UC::from(exprs).into()
        }
    }
    impl<UC: UnassignedTblExpressionCompound> From<Arc<[Self]>> for UnassignedTblExpressionEnum<UC>
    where
        UC: From<Arc<[Self]>>,
    {
        fn from(exprs: Arc<[Self]>) -> Self {
            UC::from(exprs).into()
        }
    }
    impl<UC: UnassignedTblExpressionCompound> From<Vec<Self>> for UnassignedTblExpressionEnum<UC>
    where
        UC: From<Vec<Self>>,
    {
        fn from(exprs: Vec<Self>) -> Self {
            UC::from(exprs).into()
        }
    }

    impl<UC: UnassignedTblExpressionCompound + FromIterator<Self>> FromIterator<Self>
        for UnassignedTblExpressionEnum<UC>
    {
        fn from_iter<T: IntoIterator<Item = Self>>(iter: T) -> Self {
            Self::Compound(UC::from_iter(iter))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum AtomOrVariableOrCompoundLength {
    Atom(TblExpressionAtom),
    Variable(TblExpressionVariable),
    CompoundLength(usize),
}
