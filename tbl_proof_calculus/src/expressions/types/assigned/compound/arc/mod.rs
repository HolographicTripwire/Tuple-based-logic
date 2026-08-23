use std::sync::Arc;

use crate::expressions::{
    paths::{
        TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
    },
    types::assigned::{
        TblExpression,
        compound::TblExpressionCompound,
        r#enum::{ArcTblExpression, TblExpressionEnum},
        subexpressions::{ParentOfImmediateSubexpressions, ParentOfSubexpressions},
    },
};

/// A compound unit in Tuple-Based Logic, which are used to build up [Propositions](Proposition)

#[derive(Clone, Debug, Hash, Eq)]
pub struct ArcTblExpressionCompound(Arc<[ArcTblExpression]>);

impl<E: TblExpression, C: TblExpressionCompound<InnerExpr = E>> PartialEq<C> for ArcTblExpressionCompound
where
    ArcTblExpression: PartialEq<E>,
{
    fn eq(&self, other: &C) -> bool {
        let self_expressions = self.get_immediate_subexpressions().into_iter();
        let other_expressions = other.get_immediate_subexpressions().into_iter();
        self_expressions
            .zip(other_expressions)
            .all(|(self_expr, other_expr): (&ArcTblExpression, &E)| self_expr == other_expr)
    }
}

impl TblExpressionCompound for ArcTblExpressionCompound {
    type InnerExpr = ArcTblExpression;

    fn as_slice(&self) -> &[ArcTblExpression] {
        &self.0
    }
    fn replace(
        &self,
        to_replace: &TblExpression<Self>,
        replace_with: &TblExpression<Self>,
    ) -> Self {
        self.0
            .iter()
            .map(|v| v.replace(to_replace, replace_with))
            .collect()
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl ParentOfImmediateSubexpressions<ArcTblExpression> for ArcTblExpressionCompound {
    fn get_immediate_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = ImmediateTblSubexpressionInExpressionPath> {
        (0..self.0.len()).map(|x| x.into())
    }
    fn get_immediate_subexpression(
        &self,
        path: &ImmediateTblSubexpressionInExpressionPath,
    ) -> Result<&ArcTblExpression, ()> {
        self.0.get(path.0).ok_or(())
    }
}

impl ParentOfSubexpressions<ArcTblExpression> for ArcTblExpressionCompound {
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
    ) -> Result<&ArcTblExpression, ()> {
        let v = path.0.get(0).ok_or(())?;
        let inner: &ArcTblExpression = self.get_immediate_subexpression(v)?;
        if 1 == path.0.len() {
            Ok(inner)
        } else {
            inner.get_subexpressions_helper(path, 1)
        }
    }
}

mod from {
    use std::{rc::Rc, sync::Arc};

    use crate::expressions::types::assigned::{
        TblExpression,
        compound::{
            arc::{ArcTblExpression, ArcTblExpressionCompound},
            r#box::BoxTblExpressionCompound,
            rc::RcTblExpressionCompound,
        },
    };

    impl<const N: usize> From<[ArcTblExpression; N]> for ArcTblExpressionCompound {
        fn from(exprs: [ArcTblExpression; N]) -> Self {
            Self(Arc::new(exprs))
        }
    }
    impl From<Box<[ArcTblExpression]>> for ArcTblExpressionCompound {
        fn from(exprs: Box<[ArcTblExpression]>) -> Self {
            Self(exprs.into())
        }
    }
    impl From<Rc<[ArcTblExpression]>> for ArcTblExpressionCompound {
        fn from(exprs: Rc<[ArcTblExpression]>) -> Self {
            Self(Arc::from(exprs.into_iter().as_slice()))
        }
    }
    impl From<Arc<[ArcTblExpression]>> for ArcTblExpressionCompound {
        fn from(exprs: Arc<[ArcTblExpression]>) -> Self {
            Self(exprs)
        }
    }
    impl From<Vec<ArcTblExpression>> for ArcTblExpressionCompound {
        fn from(exprs: Vec<ArcTblExpression>) -> Self {
            Self(exprs.into())
        }
    }
    impl FromIterator<ArcTblExpression> for ArcTblExpressionCompound {
        fn from_iter<T: IntoIterator<Item = ArcTblExpression>>(iter: T) -> Self {
            Self(iter.into_iter().collect())
        }
    }

    impl<'a> From<&'a Self> for ArcTblExpressionCompound {
        fn from(value: &'a Self) -> Self {
            value.clone()
        }
    }
    impl From<&BoxTblExpressionCompound> for ArcTblExpressionCompound {
        fn from(value: &BoxTblExpressionCompound) -> Self {
            value.0.iter().map(|i| i.into()).collect()
        }
    }
    impl From<&RcTblExpressionCompound> for ArcTblExpressionCompound {
        fn from(value: &RcTblExpressionCompound) -> Self {
            value.0.iter().map(|i| i.into()).collect()
        }
    }
}
