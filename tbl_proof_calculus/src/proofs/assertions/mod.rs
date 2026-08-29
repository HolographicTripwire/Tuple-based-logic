mod atomicity_check;
mod atomicity_equality_check;
mod atomicity_inequality_check;
mod functional;
mod length_check;
mod length_equality_check;
mod length_inequality_check;
mod value_check;
mod value_equality_check;
mod value_inequality_check;

use std::fmt::Display;

pub use atomicity_check::*;
pub use atomicity_equality_check::*;
pub use atomicity_inequality_check::*;
pub use functional::*;
pub use length_check::*;
pub use length_equality_check::*;
pub use length_inequality_check::*;
use path_lib::obj_at_path::OwnedObjAtPath;
pub use value_check::*;
pub use value_equality_check::*;
pub use value_inequality_check::*;

use crate::{
    expressions::{
        paths::{
            TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
        }, types::assigned::{
            HomogenousTblExpression, OwnedTblExpressionAtPath, TblExpression, TblExpressionAtPath, compound::TblExpressionCompound, r#enum::TblExpressionEnum, subexpressions::{
                LocatedParentOfImmediateSubexpressions, ParentOfImmediateSubexpressions,
                ParentOfSubexpressions,
            },
        },
    }, proof_calculus_derived::path_composites::{
        TblExpressionInInference, TblExpressionInInferencePath,
    },
};

pub struct ExpressionSubpathError<Expr: TblExpression, ParentPath> {
    pub subpath: TblSubexpressionInExpressionPath,
    pub expression: OwnedTblExpressionAtPath<Expr, ParentPath>,
}

pub fn format_expression_subpath_error<Expr: TblExpression, Path: Display>(
    err: ExpressionSubpathError<Expr, Path>,
) -> String {
    return format!(
        "Expression at {path} has no subexpression at subpath {subpath}",
        path = err.expression.path,
        subpath = err.subpath
    );
}

pub fn expression_subexpression<
    'a,
    Expr: TblExpression,
    ParentPath: Clone,
    ExprInner: HomogenousTblExpression,
    JoinedPath: From<(ParentPath, TblSubexpressionInExpressionPath)>,
>(
    expression: &'a TblExpressionAtPath<'a, Expr, ParentPath>,
    subpath: TblSubexpressionInExpressionPath,
) -> Result<TblExpressionAtPath<'a, Expr, JoinedPath>, ExpressionSubpathError<Expr, ParentPath>> {
    let result = match expression.obj.as_enum().as_ref() {
        TblExpressionEnum::Atom(_) => None,
        TblExpressionEnum::Compound(compound) => {
            Some(compound.get_located_subexpression(subpath.clone()))
        }
    };
    match result {
        Some(Ok(subexpression)) => Ok(subexpression.prepend_path_to_self(expression.path.clone())),
        None | Some(Err(_)) => Err(ExpressionSubpathError {
            subpath,
            expression: expression.clone().into(),
        }),
    }
    /*
    TODO: Fix or delete
    let child: Result<ExpressionInProof, ()> = expression
        .get_located_child_owned(subpath)
        .map(|e| e.replace_path(|p: PathPair<ProofSubexpressionPath,AtomicSubexpressionPath>| p.into()) );

    for atom in subpath.paths() {
        let child: Result<ObjAtPath<'a, Expression, ProofSubexpressionPath>, ()> = expression
            .get_located_child( *atom)
            .map(|e| e.replace_path(|p: PathPair<ProofSubexpressionPath,AtomicSubexpressionPath>| p.into()) );
        match child {
                Ok(e) => { expression = e; }
                Err(_) => { return Err(ProofStepSpecificationError::from_inner(expression_subpath_stringifier(subpath).assign([expression.into_owned()]))) }
        };
    }
    Ok(expression)
     */
}

pub fn expression_as_slice_in_inference<
    'a,
    OuterExpr: TblExpression<EnumCompound = C> + ParentOfImmediateSubexpressions<InnerExpr>,
    C: TblExpressionCompound<InnerExpr = InnerExpr>,
    InnerExpr: TblExpression,
    Path: Clone,
>(
    expression: &'a TblExpressionAtPath<'a, OuterExpr, Path>,
) -> Result<Box<[TblExpressionInInference<'a, InnerExpr>]>, ExpressionCheckInatomicError<Path>>
where
    TblExpressionInInferencePath: From<(Path, ImmediateTblSubexpressionInExpressionPath)>,
{
    expression_as_slice(expression)
}
pub fn expression_as_slice<
    'a,
    OuterExpr: TblExpression + ParentOfImmediateSubexpressions<InnerExpr>,
    InnerExpr: TblExpression,
    Path: 'a + Clone,
    JoinedPath: From<(Path, ImmediateTblSubexpressionInExpressionPath)>,
>(
    expression: &'a TblExpressionAtPath<'a, OuterExpr, Path>,
) -> Result<Box<[TblExpressionAtPath<'a, InnerExpr, JoinedPath>]>, ExpressionCheckInatomicError<Path>>
{
    if let TblExpressionEnum::Atom(atom) = expression.obj.as_enum().as_ref() {
        Err(ExpressionCheckInatomicError(OwnedObjAtPath {
            obj: *atom,
            path: expression.path.clone(),
        }))
    } else {
        Ok(expression
            .get_located_immediate_subexpressions()
            .into_iter()
            .map(|obj| obj.into())
            .collect())
    }
}

pub fn expression_into_slice_in_inference<
    'a,
    Expr: TblExpression + ParentOfImmediateSubexpressions<ExprInner>,
    ExprPath: 'a + Clone,
    ExprInner: TblExpression,
>(
    expression: TblExpressionAtPath<'a, Expr, ExprPath>,
) -> Result<Box<[TblExpressionInInference<'a, ExprInner>]>, ExpressionCheckInatomicError<ExprPath>>
where
    TblExpressionInInferencePath: From<(ExprPath, ImmediateTblSubexpressionInExpressionPath)>,
{
    expression_into_slice(expression)
}
pub fn expression_into_slice<
    'a,
    Expr: TblExpression + ParentOfImmediateSubexpressions<ExprInner>,
    ExprPath: 'a + Clone,
    ExprInner: TblExpression,
    ExprInnerPath: From<(ExprPath, ImmediateTblSubexpressionInExpressionPath)>,
>(
    expression: TblExpressionAtPath<'a, Expr, ExprPath>,
) -> Result<
    Box<[TblExpressionAtPath<'a, ExprInner, ExprInnerPath>]>,
    ExpressionCheckInatomicError<ExprPath>,
> {
    if let TblExpressionEnum::Atom(atom) = expression.obj.as_enum().as_ref() {
        Err(ExpressionCheckInatomicError(OwnedObjAtPath {
            obj: *atom,
            path: expression.path,
        }))
    } else {
        Ok(expression
            .into_located_immediate_subexpressions()
            .into_iter()
            .collect())
    }
}

pub fn expression_as_sized_slice_in_inference<
    'a,
    const EXPECTED_SIZE: usize,
    Expr: TblExpression + ParentOfImmediateSubexpressions<ExprInner>,
    Path: Clone,
    ExprInner: TblExpression
>(
    expression: &'a TblExpressionAtPath<'a, Expr, Path>,
) -> Result<
    Box<[TblExpressionInInference<'a, ExprInner>; EXPECTED_SIZE]>,
    ExpressionLengthCheckError<Expr, Path>,
>
where
    TblExpressionInInferencePath: From<(Path, ImmediateTblSubexpressionInExpressionPath)>,
{
    expression_as_sized_slice(expression)
}
pub fn expression_as_sized_slice<
    'a,
    const EXPECTED_SIZE: usize,
    Expr: TblExpression + ParentOfImmediateSubexpressions<ExprInner>,
    Path: Clone,
    ExprInner: TblExpression,
    JoinedPath: From<(Path, ImmediateTblSubexpressionInExpressionPath)>,
>(
    expression: &'a TblExpressionAtPath<'a, Expr, Path>,
) -> Result<
    Box<[TblExpressionAtPath<'a, ExprInner, JoinedPath>; EXPECTED_SIZE]>,
    ExpressionLengthCheckError<Expr, Path>,
> {
    Ok(expression_as_slice(expression)
        .map_err(|_| ExpressionLengthCheckError {
            expected_length: EXPECTED_SIZE,
            expression: expression.clone().into(),
        })?
        .try_into()
        .map_err(|_| ExpressionLengthCheckError {
            expected_length: EXPECTED_SIZE,
            expression: expression.clone().into(),
        })?)
}
// pub fn expression_into_sized_slice<'a,const EXPECTED_SIZE: usize,C:CompoundTblExpression,Path:Clone + From<(Path,ImmediateSubexpressionInExpressionPath)>>(expression: TblExpressionAtPath<'a,C,Path>) -> Result<Box<[TblExpressionAtPath<'a,C,Path>; EXPECTED_SIZE]>,ExpressionLengthCheckError<C,Path>> {
//     Ok(expression_into_slice(expression.clone())
//         .map_err(|_| ExpressionLengthCheckError{
//             expected_length: EXPECTED_SIZE,
//             expression: expression.clone().into()
//         })?
//         .try_into()
//         .map_err(|_| ExpressionLengthCheckError{
//             expected_length: EXPECTED_SIZE,
//             expression: expression.clone().into()
//         })?)
// }
