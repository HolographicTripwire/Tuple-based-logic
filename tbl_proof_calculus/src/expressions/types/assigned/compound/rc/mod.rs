use std::rc::Rc;

use crate::expressions::{
    paths::{
        TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
    }, types::assigned::{
        compound::TblExpressionCompound, r#enum::RcTblExpression, subexpressions::{ParentOfImmediateSubexpressions, ParentOfSubexpressions},
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RcTblExpressionCompound(pub Rc<[RcTblExpression]>);
impl TblExpressionCompound for RcTblExpressionCompound {
    type InnerExpr = RcTblExpression;

    fn len(&self) -> usize {
        self.0.len()
    }
    fn as_slice(&self) -> &[RcTblExpression] {
        &self.0
    }
    fn replace(
        &self,
        to_replace: &RcTblExpression,
        replace_with: &RcTblExpression,
    ) -> Self {
        self.0
            .iter()
            .map(|v| v.replace(to_replace, replace_with))
            .collect()
    }
}

impl ParentOfImmediateSubexpressions<RcTblExpression> for RcTblExpressionCompound {
    fn get_immediate_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = ImmediateTblSubexpressionInExpressionPath> {
        (0..self.0.len()).map(|x| x.into())
    }

    fn get_immediate_subexpression(
        &self,
        path: &ImmediateTblSubexpressionInExpressionPath,
    ) -> Result<&RcTblExpression, ()> {
        self.0.get(path.0).ok_or(())
    }
}

impl ParentOfSubexpressions<RcTblExpression> for RcTblExpressionCompound {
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
    ) -> Result<&RcTblExpression, ()> {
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

    use crate::expressions::types::assigned::{
        TblExpression, compound::{
            arc::ArcTblExpressionCompound, r#box::BoxTblExpressionCompound,
            rc::RcTblExpressionCompound,
        }, r#enum::RcTblExpression,
    };

    impl<const N: usize> From<[RcTblExpression; N]> for RcTblExpressionCompound {
        fn from(exprs: [RcTblExpression; N]) -> Self {
            Self(Rc::new(exprs))
        }
    }
    impl From<Box<[RcTblExpression]>> for RcTblExpressionCompound {
        fn from(exprs: Box<[RcTblExpression]>) -> Self {
            Self(Rc::from(exprs))
        }
    }
    impl From<Rc<[RcTblExpression]>> for RcTblExpressionCompound {
        fn from(exprs: Rc<[RcTblExpression]>) -> Self {
            Self(exprs)
        }
    }
    impl From<Arc<[RcTblExpression]>> for RcTblExpressionCompound {
        fn from(exprs: Arc<[RcTblExpression]>) -> Self {
            Self(Rc::from(exprs.into_iter().as_slice()))
        }
    }
    impl From<Vec<RcTblExpression>> for RcTblExpressionCompound {
        fn from(exprs: Vec<RcTblExpression>) -> Self {
            Self(exprs.into())
        }
    }
    impl FromIterator<RcTblExpression> for RcTblExpressionCompound {
        fn from_iter<T: IntoIterator<Item = RcTblExpression>>(iter: T) -> Self {
            Self(iter.into_iter().collect())
        }
    }

    impl<'a> From<&'a Self> for RcTblExpressionCompound {
        fn from(value: &'a Self) -> Self {
            value.clone()
        }
    }
    impl From<&BoxTblExpressionCompound> for RcTblExpressionCompound {
        fn from(value: &BoxTblExpressionCompound) -> Self {
            value.0.iter().map(|i| i.into()).collect()
        }
    }
    impl From<&ArcTblExpressionCompound> for RcTblExpressionCompound {
        fn from(value: &ArcTblExpressionCompound) -> Self {
            value.0.iter().map(|i| i.into()).collect()
        }
    }
}
