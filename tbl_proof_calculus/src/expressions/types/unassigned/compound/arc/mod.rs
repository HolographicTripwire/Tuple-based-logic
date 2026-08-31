use std::sync::Arc;

use crate::expressions::{
    paths::{
        TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
    },
    types::unassigned::{
        UnassignedTblExpressionEnum,
        compound::UnassignedTblExpressionCompound,
        subexpressions::{
            ParentOfUnassignedSubexpressions, immediate::ParentOfImmediateUnassignedSubexpressions,
        },
    },
};

/// A compound unit in Tuple-Based Logic, which are used to build up [Propositions](Proposition)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnassignedArcCompoundTblExpression(
    pub Arc<[UnassignedTblExpressionEnum<UnassignedArcCompoundTblExpression>]>,
);
impl UnassignedTblExpressionCompound for UnassignedArcCompoundTblExpression {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn as_slice(&self) -> &[UnassignedTblExpressionEnum<Self>] {
        &self.0
    }
    fn replace(
        &self,
        to_replace: &UnassignedTblExpressionEnum<Self>,
        replace_with: &UnassignedTblExpressionEnum<Self>,
    ) -> Self {
        self.0
            .iter()
            .map(|v| v.replace(to_replace, replace_with))
            .collect()
    }
}

impl ParentOfImmediateUnassignedSubexpressions<UnassignedArcCompoundTblExpression>
    for UnassignedArcCompoundTblExpression
{
    fn get_immediate_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = ImmediateTblSubexpressionInExpressionPath> {
        (0..self.0.len()).map(|x| x.into())
    }
    fn get_immediate_subexpression(
        &self,
        path: &ImmediateTblSubexpressionInExpressionPath,
    ) -> Result<&UnassignedTblExpressionEnum<UnassignedArcCompoundTblExpression>, ()> {
        self.0.get(path.0).ok_or(())
    }
}

impl ParentOfUnassignedSubexpressions<UnassignedArcCompoundTblExpression>
    for UnassignedArcCompoundTblExpression
{
    fn get_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = TblSubexpressionInExpressionPath> {
        let immediate = self
            .get_immediate_subexpression_paths()
            .into_iter()
            .map(|x| x.into());
        let deferred = self
            .get_located_immediate_subexpressions()
            .into_iter()
            .map(|x| x.obj.get_subexpression_paths())
            .flatten();
        immediate.chain(deferred)
    }

    fn get_subexpression(
        &self,
        path: &TblSubexpressionInExpressionPath,
    ) -> Result<&UnassignedTblExpressionEnum<UnassignedArcCompoundTblExpression>, ()> {
        let v = path.0.get(0).ok_or(())?;
        let inner = self.get_immediate_subexpression(v)?;
        if 1 == path.0.len() {
            Ok(inner)
        } else {
            inner.get_subexpressions_helper(path, 1)
        }
    }
}

mod from {
    use std::{rc::Rc, sync::Arc};

    use itertools::Itertools;

    use crate::expressions::types::{
        assigned::{
            TblExpression, compound::{TblExpressionCompound, arc::ArcTblExpressionCompound}, r#enum::ArcTblExpression,
        }, unassigned::{
            ArcUnassignedTblExpression, UnassignedTblExpressionEnum,
            compound::{
                arc::UnassignedArcCompoundTblExpression, r#box::UnassignedBoxCompoundTblExpression,
                rc::UnassignedRcCompoundTblExpression,
            },
            variable::TblExpressionVariable,
        },
    };

    impl<C: TblExpressionCompound> From<&C> for UnassignedArcCompoundTblExpression {
        fn from(value: &C) -> Self {
            value
                .as_slice()
                .iter()
                .map(|v| UnassignedTblExpressionEnum::from(v))
                .collect()
        }
    }
    // impl <C: CompoundTblExpression + FromIterator<TblExpression<C>>,Err> TryInto<C> for &UnassignedArcCompoundTblExpression
    // where for<'a> &'a ArcUnassignedTblExpression: TryInto<TblExpression<C>,Error=Err> {
    //     type Error = Err;
    //     fn try_into(self) -> Result<C, Self::Error>
    //         { self.0.iter().map(|v| TblExpression::from(v)).collect() }
    // }
    impl TryInto<ArcTblExpressionCompound> for &UnassignedArcCompoundTblExpression {
        type Error = TblExpressionVariable;
        fn try_into(self) -> Result<ArcTblExpressionCompound, Self::Error> {
            self.0
                .iter()
                .map(|v| <&ArcUnassignedTblExpression as TryInto<ArcTblExpression>>::try_into(v))
                .try_collect()
        }
    }

    impl<const N: usize> From<[UnassignedTblExpressionEnum<Self>; N]>
        for UnassignedArcCompoundTblExpression
    {
        fn from(exprs: [UnassignedTblExpressionEnum<Self>; N]) -> Self {
            Self(Arc::new(exprs))
        }
    }
    impl From<Box<[UnassignedTblExpressionEnum<Self>]>> for UnassignedArcCompoundTblExpression {
        fn from(exprs: Box<[UnassignedTblExpressionEnum<Self>]>) -> Self {
            Self(exprs.into())
        }
    }
    impl From<Rc<[UnassignedTblExpressionEnum<Self>]>> for UnassignedArcCompoundTblExpression {
        fn from(exprs: Rc<[UnassignedTblExpressionEnum<Self>]>) -> Self {
            Self(Arc::from(exprs.into_iter().as_slice()))
        }
    }
    impl From<Arc<[UnassignedTblExpressionEnum<Self>]>> for UnassignedArcCompoundTblExpression {
        fn from(exprs: Arc<[UnassignedTblExpressionEnum<Self>]>) -> Self {
            Self(exprs)
        }
    }
    impl From<Vec<UnassignedTblExpressionEnum<Self>>> for UnassignedArcCompoundTblExpression {
        fn from(exprs: Vec<UnassignedTblExpressionEnum<Self>>) -> Self {
            Self(exprs.into())
        }
    }
    impl FromIterator<UnassignedTblExpressionEnum<Self>> for UnassignedArcCompoundTblExpression {
        fn from_iter<T: IntoIterator<Item = UnassignedTblExpressionEnum<Self>>>(iter: T) -> Self {
            Self(iter.into_iter().collect())
        }
    }

    impl From<&UnassignedBoxCompoundTblExpression> for UnassignedArcCompoundTblExpression {
        fn from(value: &UnassignedBoxCompoundTblExpression) -> Self {
            value
                .0
                .iter()
                .map(|i| match i {
                    UnassignedTblExpressionEnum::Atom(atomic) => UnassignedTblExpressionEnum::Atom(*atomic),
                    UnassignedTblExpressionEnum::Variable(variable) => {
                        UnassignedTblExpressionEnum::Variable(*variable)
                    }
                    UnassignedTblExpressionEnum::Compound(compound) => {
                        UnassignedTblExpressionEnum::Compound(UnassignedArcCompoundTblExpression::from(
                            compound,
                        ))
                    }
                })
                .collect()
        }
    }
    impl From<&UnassignedRcCompoundTblExpression> for UnassignedArcCompoundTblExpression {
        fn from(value: &UnassignedRcCompoundTblExpression) -> Self {
            value
                .0
                .iter()
                .map(|i| match i {
                    UnassignedTblExpressionEnum::Atom(atomic) => UnassignedTblExpressionEnum::Atom(*atomic),
                    UnassignedTblExpressionEnum::Variable(variable) => {
                        UnassignedTblExpressionEnum::Variable(*variable)
                    }
                    UnassignedTblExpressionEnum::Compound(compound) => {
                        UnassignedTblExpressionEnum::Compound(UnassignedArcCompoundTblExpression::from(
                            compound,
                        ))
                    }
                })
                .collect()
        }
    }
}
