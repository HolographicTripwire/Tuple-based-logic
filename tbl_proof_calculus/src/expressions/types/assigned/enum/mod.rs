use std::borrow::Cow;

use crate::expressions::{
    TblExpressionLength, paths::{
        TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
    }, types::assigned::{
        HomogenousTblExpression, TblExpression, atom::TblExpressionAtom, compound::{
            TblExpressionCompound, arc::ArcTblExpressionCompound, r#box::BoxTblExpressionCompound,
            rc::RcTblExpressionCompound,
        }, subexpressions::{
            ParentOfImmediateSubexpressions, ParentOfSubexpressions, TblSubexpressionInExpression,
            iterators::depth_first::counterclockwise::{
                CounterclockwiseDepthFirstLocatedTblSubexpressionIterator,
                CounterclockwiseDepthFirstTblSubexpressionIterator,
            },
        },
    },
};

pub mod at_path;

#[derive(Debug, Clone, Eq, Hash)]
pub enum TblExpressionEnum<C: TblExpressionCompound> {
    Atom(TblExpressionAtom),
    Compound(C),
}
// pub type RefTblExpression = TblExpressionEnum<RefTblExpressionCompound>;
pub type BoxTblExpression = TblExpressionEnum<BoxTblExpressionCompound>;
pub type RcTblExpression = TblExpressionEnum<RcTblExpressionCompound>;
pub type ArcTblExpression = TblExpressionEnum<ArcTblExpressionCompound>;

impl<
    C1: TblExpressionCompound + PartialEq<C2>,
    C2: TblExpressionCompound,
    E: TblExpression<EnumCompound = C2>,
> PartialEq<E> for TblExpressionEnum<C1>
{
    fn eq(&self, other: &E) -> bool {
        match (self.as_enum().as_ref(), other.as_enum().as_ref()) {
            (TblExpressionEnum::Atom(atom_left), TblExpressionEnum::Atom(atom_right)) => {
                atom_left == atom_right
            }
            (
                TblExpressionEnum::Compound(compound_left),
                TblExpressionEnum::Compound(compound_right),
            ) => compound_left == compound_right,
            _ => false,
        }
    }
}

impl<C: TblExpressionCompound> TblExpression for TblExpressionEnum<C> {
    fn is_atom(&self) -> bool {
        if let TblExpressionEnum::Atom(_) = self {
            true
        } else {
            false
        }
    }
    fn is_compound(&self) -> bool {
        if let TblExpressionEnum::Compound(_) = self {
            true
        } else {
            false
        }
    }
    fn len(&self) -> TblExpressionLength {
        match self {
            TblExpressionEnum::Atom(_) => TblExpressionLength::Atomic,
            TblExpressionEnum::Compound(expressions) => {
                TblExpressionLength::Compound(expressions.len())
            }
        }
    }

    type EnumCompound = C;
    fn as_enum(&self) -> Cow<TblExpressionEnum<Self::EnumCompound>> {
        Cow::Borrowed(&self)
    }
}

impl<C: TblExpressionCompound<InnerExpr = TblExpressionEnum<C>>> TblExpressionEnum<C> {
    fn replace(
        &self,
        to_replace: &TblExpressionEnum<C>,
        replace_with: &TblExpressionEnum<C>,
    ) -> Self {
        if self == to_replace {
            replace_with.clone()
        } else if let TblExpressionEnum::Compound(compound) = self {
            TblExpressionEnum::Compound(compound.replace(to_replace, replace_with))
        } else {
            self.clone()
        }
    }
}

impl<C: TblExpressionCompound> TryInto<TblExpressionAtom> for TblExpressionEnum<C> {
    type Error = ();
    fn try_into(self) -> Result<TblExpressionAtom, Self::Error> {
        match self {
            TblExpressionEnum::Atom(atom) => Ok(atom),
            TblExpressionEnum::Compound(_) => Err(()),
        }
    }
}
// impl <C: TblExpressionCompound> TryInto<C> for TblExpressionEnum<C> {
//     type Error = ();
//     fn try_into(self) -> Result<C, Self::Error> { match self {
//         TblExpression::Atomic(_) => Err(()),
//         TblExpression::Compound(compound) => Ok(compound),
//     }}
// }

impl<C: TblExpressionCompound<InnerExpr = InnerExpr>, InnerExpr: TblExpression>
    ParentOfImmediateSubexpressions<InnerExpr> for TblExpressionEnum<C>
{
    fn get_immediate_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = ImmediateTblSubexpressionInExpressionPath> {
        match self {
            TblExpressionEnum::Atom(_) => Box::from_iter([]),
            TblExpressionEnum::Compound(compound) => compound
                .get_immediate_subexpression_paths()
                .into_iter()
                .collect(),
        }
    }

    fn get_immediate_subexpression(
        &self,
        path: &ImmediateTblSubexpressionInExpressionPath,
    ) -> Result<&InnerExpr, ()> {
        match self {
            TblExpressionEnum::Atom(_) => Err(()),
            TblExpressionEnum::Compound(c) => c.get_immediate_subexpression(path),
        }
    }
}
impl<C: TblExpressionCompound<InnerExpr = InnerExpr>, InnerExpr: HomogenousTblExpression>
    ParentOfSubexpressions<InnerExpr> for TblExpressionEnum<C>
{
    fn get_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = TblSubexpressionInExpressionPath> {
        self.get_located_subexpressions()
            .into_iter()
            .map(|expr| expr.path)
    }
    fn get_subexpression(&self, path: &TblSubexpressionInExpressionPath) -> Result<&InnerExpr, ()> {
        self.get_subexpressions_helper(path, 0)
    }

    fn get_subexpressions<'a>(&'a self) -> impl IntoIterator<Item = &'a InnerExpr>
    where
        InnerExpr: 'a,
    {
        CounterclockwiseDepthFirstTblSubexpressionIterator::new(self)
    }
    fn get_located_subexpressions<'a>(
        &'a self,
    ) -> impl IntoIterator<Item = TblSubexpressionInExpression<'a, InnerExpr>>
    where
        InnerExpr: 'a,
    {
        CounterclockwiseDepthFirstLocatedTblSubexpressionIterator::new(self)
    }
}

mod from {
    use std::{rc::Rc, sync::Arc};

    use crate::expressions::types::assigned::{
        TblExpression, atom::TblExpressionAtom, compound::TblExpressionCompound,
        r#enum::TblExpressionEnum,
    };

    impl<C: TblExpressionCompound> From<TblExpressionAtom> for TblExpressionEnum<C> {
        fn from(id: TblExpressionAtom) -> Self {
            Self::Atom(id)
        }
    }
    impl<C: TblExpressionCompound> From<u16> for TblExpressionEnum<C> {
        fn from(id: u16) -> Self {
            TblExpressionAtom(id).into()
        }
    }
    impl<C: TblExpressionCompound> From<C> for TblExpressionEnum<C> {
        fn from(expr: C) -> Self {
            Self::Compound(expr)
        }
    }
    impl<C1: TblExpressionCompound, C2: TblExpressionCompound + for<'a> From<&'a C1>>
        From<&TblExpressionEnum<C1>> for TblExpressionEnum<C2>
    {
        fn from(value: &TblExpressionEnum<C1>) -> Self {
            match value {
                TblExpressionEnum::Atom(atomic) => TblExpressionEnum::Atom(*atomic),
                TblExpressionEnum::Compound(compound) => {
                    TblExpressionEnum::Compound(compound.into())
                }
            }
        }
    }

    impl<const N: usize, C: TblExpressionCompound> From<[Self; N]> for TblExpressionEnum<C>
    where
        C: From<[Self; N]>,
    {
        fn from(exprs: [Self; N]) -> Self {
            C::from(exprs).into()
        }
    }
    impl<C: TblExpressionCompound> From<Box<[Self]>> for TblExpressionEnum<C>
    where
        C: From<Box<[Self]>>,
    {
        fn from(exprs: Box<[Self]>) -> Self {
            C::from(exprs).into()
        }
    }
    impl<C: TblExpressionCompound> From<Rc<[Self]>> for TblExpressionEnum<C>
    where
        C: From<Rc<[Self]>>,
    {
        fn from(exprs: Rc<[Self]>) -> Self {
            C::from(exprs).into()
        }
    }
    impl<C: TblExpressionCompound> From<Arc<[Self]>> for TblExpressionEnum<C>
    where
        C: From<Arc<[Self]>>,
    {
        fn from(exprs: Arc<[Self]>) -> Self {
            C::from(exprs).into()
        }
    }
    impl<C: TblExpressionCompound> From<Vec<Self>> for TblExpressionEnum<C>
    where
        C: From<Vec<Self>>,
    {
        fn from(exprs: Vec<Self>) -> Self {
            C::from(exprs).into()
        }
    }

    impl<C: TblExpressionCompound + FromIterator<Self>> FromIterator<Self> for TblExpressionEnum<C> {
        fn from_iter<T: IntoIterator<Item = Self>>(iter: T) -> Self {
            Self::Compound(C::from_iter(iter))
        }
    }
}
