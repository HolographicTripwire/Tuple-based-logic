use crate::expressions::{
    paths::{
        TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
    }, types::assigned::{
        TblExpression, compound::TblExpressionCompound, r#enum::BoxTblExpression, subexpressions::{ParentOfImmediateSubexpressions, ParentOfSubexpressions},
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BoxTblExpressionCompound(pub Box<[BoxTblExpression]>);
impl TblExpressionCompound for BoxTblExpressionCompound {
    type InnerExpr = BoxTblExpression;

    fn len(&self) -> usize {
        self.0.len()
    }
    fn as_slice(&self) -> &[BoxTblExpression] {
        &self.0
    }
    fn replace(
        &self,
        to_replace: &BoxTblExpression,
        replace_with: &BoxTblExpression,
    ) -> Self {
        self.0
            .iter()
            .map(|v| v.replace(to_replace, replace_with))
            .collect()
    }
}

impl ParentOfImmediateSubexpressions<BoxTblExpression> for BoxTblExpressionCompound {
    fn get_immediate_subexpression_paths(
        &self,
    ) -> impl IntoIterator<Item = ImmediateTblSubexpressionInExpressionPath> {
        (0..self.0.len()).map(|x| x.into())
    }
    fn get_immediate_subexpression(
        &self,
        path: &ImmediateTblSubexpressionInExpressionPath,
    ) -> Result<&BoxTblExpression, ()> {
        self.0.get(path.0).ok_or(())
    }
}

impl ParentOfSubexpressions<BoxTblExpression> for BoxTblExpressionCompound {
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
    ) -> Result<&BoxTblExpression, ()> {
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
            TblExpressionCompound, arc::ArcTblExpressionCompound, r#box::BoxTblExpressionCompound, rc::RcTblExpressionCompound,
        }, r#enum::{BoxTblExpression, TblExpressionEnum},
    };

    impl<const N: usize> From<[BoxTblExpression; N]> for BoxTblExpressionCompound {
        fn from(exprs: [BoxTblExpression; N]) -> Self {
            Self(Box::new(exprs))
        }
    }
    impl From<Box<[BoxTblExpression]>> for BoxTblExpressionCompound {
        fn from(exprs: Box<[BoxTblExpression]>) -> Self {
            Self(exprs)
        }
    }
    impl From<Rc<[BoxTblExpression]>> for BoxTblExpressionCompound {
        fn from(exprs: Rc<[BoxTblExpression]>) -> Self {
            Self(Box::from(exprs.into_iter().as_slice()))
        }
    }
    impl From<Arc<[BoxTblExpression]>> for BoxTblExpressionCompound {
        fn from(exprs: Arc<[TblExpressionEnum<Self>]>) -> Self {
            Self(Box::from(exprs.into_iter().as_slice()))
        }
    }
    impl From<Vec<BoxTblExpression>> for BoxTblExpressionCompound {
        fn from(exprs: Vec<BoxTblExpression>) -> Self {
            Self(exprs.into())
        }
    }
    impl FromIterator<BoxTblExpression> for BoxTblExpressionCompound {
        fn from_iter<T: IntoIterator<Item = BoxTblExpression>>(iter: T) -> Self {
            Self(iter.into_iter().collect())
        }
    }

    impl<'a> From<&'a Self> for BoxTblExpressionCompound {
        fn from(value: &'a Self) -> Self {
            value.clone()
        }
    }
    impl From<&RcTblExpressionCompound> for BoxTblExpressionCompound {
        fn from(value: &RcTblExpressionCompound) -> Self {
            value.0.iter().map(|i| i.into()).collect()
        }
    }
    impl From<&ArcTblExpressionCompound> for BoxTblExpressionCompound {
        fn from(value: &ArcTblExpressionCompound) -> Self {
            value.iter().map(|i| i.into()).collect()
        }
    }
}
