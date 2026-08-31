use std::collections::HashMap;

use crate::expressions::types::assigned::{
    binding::binders::TblExpressionBinder, r#enum::ArcTblExpression,
};

pub struct AtomicTblExpressionMap<T> {
    values: HashMap<ArcTblExpression, T>,
    tracker: TblExpressionBinder<ArcTblExpression>,
}
