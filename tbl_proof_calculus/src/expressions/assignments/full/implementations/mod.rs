use itertools::Itertools;
use proof_calculus::utils::{
    collections::maps::KeyConflictError,
    traits::map::{Map, MapWithoutConflicts},
};

use crate::expressions::{
        assignments::full::errors::{
            assignment::TblAssignmentError,
            reverse_assignment::{
                TblReverseAssignmentError, TblReverseAssignmentVariableConflictError,
            },
        }, paths::{
            TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
        }, types::{
            assigned::{TblExpression, compound::TblExpressionCompound, r#enum::TblExpressionEnum}, unassigned::{
                UnassignedTblExpression, compound::UnassignedTblExpressionCompound, r#enum::UnassignedTblExpressionEnum, variable::TblExpressionVariable,
            },
        },
    };

pub mod btree;
pub mod dense;
pub mod hash;

trait TblAssignmentHelper<Expr: TblExpression>: Default {
    fn get(&self, var: &TblExpressionVariable) -> Option<&Expr>;
    fn insert(
        &mut self,
        var: TblExpressionVariable,
        expr: Expr,
    ) -> Result<(), KeyConflictError<TblExpressionVariable, Expr>>;

    fn assign_helper<PreUexpr: UnassignedTblExpression, PostC: TblExpressionCompound>(
        &self,
        unassigned: &PreUexpr
    ) -> Result<TblExpressionEnum<PostC>, TblAssignmentError> {
        self.assign_helper_inner(&unassigned.as_enum())
    }
    fn assign_helper_inner<PreUc: UnassignedTblExpressionCompound, PostC: TblExpressionCompound>(
        &self,
        unassigned: &UnassignedTblExpressionEnum<PreUc>,
    ) -> Result<TblExpressionEnum<PostC>, TblAssignmentError>
    where
        PostC: for<'a> From<&'a Expr> + for<'a> From<&'a PreUc>
    {
        match unassigned {
            UnassignedTblExpressionEnum::Atom(atom) => Ok(TblExpressionEnum::Atom(*atom)),
            UnassignedTblExpressionEnum::Variable(variable) => match self.get(variable) {
                Some(expr) => Ok(expr.into()),
                None => Err(TblAssignmentError(*variable)),
            },
            UnassignedTblExpressionEnum::Compound(compound) => Ok(TblExpressionEnum::Compound(
                compound
                    .get_immediate_subexpressions()
                    .into_iter()
                    .map(|uexpr| {
                        self.assign_helper_inner(uexpr)
                            .map(|v| TblExpression::<PostC>::from(v))
                    })
                    .try_collect()?,
            )),
        }
    }

    fn reverse_assign_helper<
        PreUexpr: UnassignedTblExpression,
        PostExpr: TblExpressionCompound + for<'a> From<&'a Expr> + FromIterator<PostExpr>,
    >(
        unassigned: &PreUexpr,
        assigned: &PostExpr,
    ) -> Result<Self, TblReverseAssignmentError<Expr>>
    where
        Expr: for<'a> From<&'a PostExpr>,
    {
        let mut assignments = Self::default();
        let mut path = TblSubexpressionInExpressionPath::default();
        Self::reverse_assignment_helper_inner(&unassigned.as_enum(), assigned, &mut assignments, &mut path)
            .map(|_| assignments)
    }
    fn reverse_assignment_helper_inner<
        PreUc: UnassignedTblExpressionCompound,
        PostExpr: TblExpression,
    >(
        unassigned: &UnassignedTblExpressionEnum<PreUc>,
        assigned: &PostExpr,
        assignments: &mut Self,
        current_path: &mut TblSubexpressionInExpressionPath,
    ) -> Result<(), TblReverseAssignmentError<Expr>>
    where
        PostExpr: for<'a> From<&'a Expr>,
    {
        match (unassigned, assigned) {
            // If both are atoms, assert that the values of the atoms are equal
            (UnassignedTblExpressionEnum::Atom(unassigned_atom), assigned_expression) => {
                if &PostExpr::Atom(*unassigned_atom) != assigned_expression {
                    Err(TblReverseAssignmentError::atom_value_conflict(
                        *unassigned_atom,
                        assigned_expression.into(),
                        current_path.clone(),
                    ))
                } else {
                    Ok(())
                }
            } // If both are compounds, recurse
            (
                UnassignedTblExpressionEnum::Compound(unassigned_compound),
                TblExpression::Compound(assigned_compound),
            ) => {
                // Assert that the lengths of the two compounds are equal
                let unassigned_length = unassigned_compound.len();
                let assigned_length = assigned_compound.len();
                if unassigned_length != assigned_length {
                    return Err(TblReverseAssignmentError::compound_length_conflict(
                        unassigned_length,
                        assigned_length,
                        current_path.clone(),
                    ));
                }
                // Recurse, performing reverse_assign_helper on all subexpressions
                let immediate_subpaths =
                    (0..assigned_length).map(|i| ImmediateTblSubexpressionInExpressionPath(i));
                for ((unassigned_subexpression, assigned_expression), immediate_subpath) in
                    unassigned_compound
                        .as_slice()
                        .iter()
                        .zip(assigned_compound.as_slice().iter())
                        .zip(immediate_subpaths)
                {
                    current_path.0.push(immediate_subpath);
                    Self::reverse_assignment_helper_inner(
                        &unassigned_subexpression.as_enum(),
                        assigned_expression,
                        assignments,
                        current_path,
                    )?;
                    current_path.0.pop();
                }
                // If successful, return Ok
                Ok(())
            } // If the unassigned value is a variable, insert into the assignments being constructed
            (UnassignedTblExpressionEnum::Variable(variable), expr) => assignments
                .insert(*variable, expr.into())
                .map_err(|conflict| {
                    TblReverseAssignmentError::VariableConflict(
                        TblReverseAssignmentVariableConflictError(conflict),
                    )
                }),
            (UnassignedTblExpressionEnum::Compound(_), TblExpression::Atom(assigned_atom)) => {
                Err(TblReverseAssignmentError::compound_matched_with_atom(
                    *assigned_atom,
                    current_path.clone(),
                ))
            }
        }
    }
}
impl<
    Expr: TblExpression,
    M: Default + MapWithoutConflicts<TblExpressionVariable, Expr>,
> TblAssignmentHelper<Expr> for M
{
    fn get(&self, var: &TblExpressionVariable) -> Option<&Expr> {
        Map::get(self, var)
    }

    fn insert(
        &mut self,
        var: TblExpressionVariable,
        expr: Expr,
    ) -> Result<(), KeyConflictError<TblExpressionVariable, Expr>> {
        Self::insert_conflictless(self, var, expr)
    }
}
