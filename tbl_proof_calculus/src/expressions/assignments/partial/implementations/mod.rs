use itertools::Itertools;
use proof_calculus::utils::{
    collections::maps::KeyConflictError,
    traits::map::{Map, MapWithoutConflicts},
};

use crate::
    expressions::{
        assignments::partial::errors::{
            assignment::TblPartialAssignmentError,
            reverse_assignment::{
                TblPartialReverseAssignmentError, TblPartialReverseAssignmentVariableConflictError,
            },
        }, paths::{
            TblSubexpressionInExpressionPath, immediate::ImmediateTblSubexpressionInExpressionPath,
        }, types::unassigned::{
            UnassignedTblExpression, compound::UnassignedTblExpressionCompound, r#enum::UnassignedTblExpressionEnum, variable::TblExpressionVariable,
        },
    }
;

pub mod btree;
pub mod dense;
pub mod hash;

trait TblPartialAssignmentHelper<Uexpr: UnassignedTblExpression>: Default {
    fn get(&self, var: &TblExpressionVariable) -> Option<&Uexpr>;
    fn insert(
        &mut self,
        var: TblExpressionVariable,
        expr: Uexpr,
    ) -> Result<(), KeyConflictError<TblExpressionVariable, Uexpr>>;

    fn partial_assign_helper<
        PreUc: UnassignedTblExpression,
        PostUc: UnassignedTblExpressionCompound
    >(
        &self,
        unassigned: &PreUc
    ) -> Result<UnassignedTblExpressionEnum<PostUc>, TblPartialAssignmentError>{
        self.partial_assign_helper_inner(&unassigned.as_enum())
    }

    fn partial_assign_helper_inner<
        PreUc: UnassignedTblExpressionCompound,
        PostUc: UnassignedTblExpressionCompound,
    >(
        &self,
        unassigned: &UnassignedTblExpressionEnum<PreUc>,
    ) -> Result<UnassignedTblExpressionEnum<PostUc>, TblPartialAssignmentError>
    where
        PostUc: for<'a> From<&'a Uexpr>
            + for<'a> From<&'a PreUc>
    {
        match unassigned {
            UnassignedTblExpressionEnum::Atom(atom) => Ok(UnassignedTblExpressionEnum::Atom(*atom)),
            UnassignedTblExpressionEnum::Variable(variable) => match self.get(variable) {
                Some(expr) => Ok(expr.into()),
                None => Err(TblPartialAssignmentError(*variable)),
            },
            UnassignedTblExpressionEnum::Compound(compound) => Ok(UnassignedTblExpressionEnum::Compound(
                compound
                    .get_immediate_subexpressions()
                    .into_iter()
                    .map(|uexpr| {
                        self.partial_assign_helper_inner(uexpr)
                            .map(|v| UnassignedTblExpressionEnum::<PostUc>::from(v))
                    })
                    .try_collect()?,
            )),
        }
    }

    fn partial_reverse_assign_helper<
        PreUc: UnassignedTblExpressionCompound,
        PostUc: UnassignedTblExpressionCompound,
    >(
        unassigned: &UnassignedTblExpressionEnum<PreUc>,
        assigned: &UnassignedTblExpressionEnum<PostUc>,
    ) -> Result<Self, TblPartialReverseAssignmentError<Uexpr>>
    where
        Uexpr: for<'a> From<&'a PostUc>,
        PostUc: for<'a> From<&'a Uexpr> + FromIterator<UnassignedTblExpressionEnum<PostUc>>,
    {
        let mut assignments = Self::default();
        let mut path = TblSubexpressionInExpressionPath::default();
        Self::partial_reverse_assignment_helper_inner(
            unassigned,
            assigned,
            &mut assignments,
            &mut path,
        )
        .map(|_| assignments)
    }
    fn partial_reverse_assignment_helper_inner<
        PreUc: UnassignedTblExpressionCompound,
        PostUc: UnassignedTblExpressionCompound
            + for<'a> From<&'a Uexpr>
    >(
        unassigned: &UnassignedTblExpressionEnum<PreUc>,
        assigned: &UnassignedTblExpressionEnum<PostUc>,
        assignments: &mut Self,
        current_path: &mut TblSubexpressionInExpressionPath,
    ) -> Result<(), TblPartialReverseAssignmentError<Uexpr>>
    where
        Uexpr: for<'a> From<&'a PostUc>,
    {
        match (unassigned, assigned) {
            // If both are atoms, assert that the values of the atoms are equal
            (UnassignedTblExpressionEnum::Atom(unassigned_atom), subsumed_expression) => {
                if &UnassignedTblExpressionEnum::<PostUc>::Atom(*unassigned_atom) != subsumed_expression
                {
                    Err(TblPartialReverseAssignmentError::atom_value_conflict(
                        *unassigned_atom,
                        subsumed_expression.into(),
                        current_path.clone(),
                    ))
                } else {
                    Ok(())
                }
            } // If both are compounds, recurse
            (
                UnassignedTblExpressionEnum::Compound(unassigned_compound),
                UnassignedTblExpressionEnum::Compound(assigned_compound),
            ) => {
                // Assert that the lengths of the two compounds are equal
                let unassigned_length = unassigned_compound.len();
                let assigned_length = assigned_compound.len();
                if unassigned_length != assigned_length {
                    return Err(TblPartialReverseAssignmentError::compound_length_conflict(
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
                    Self::partial_reverse_assignment_helper_inner(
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
            (UnassignedTblExpressionEnum::Variable(unassigned_variable), expr) => assignments
                .insert(*unassigned_variable, expr.into())
                .map_err(|conflict| {
                    TblPartialReverseAssignmentError::VariableConflict(
                        TblPartialReverseAssignmentVariableConflictError(conflict),
                    )
                }),
            (
                UnassignedTblExpressionEnum::Compound(_),
                UnassignedTblExpressionEnum::Atom(assigned_atom),
            ) => Err(
                TblPartialReverseAssignmentError::compound_matched_with_atom(
                    *assigned_atom,
                    current_path.clone(),
                ),
            ),
            (
                UnassignedTblExpressionEnum::Compound(_),
                UnassignedTblExpressionEnum::Variable(assigned_variable),
            ) => Err(
                TblPartialReverseAssignmentError::compound_matched_with_variable(
                    *assigned_variable,
                    current_path.clone(),
                ),
            ),
        }
    }
}

impl<
    Expr: UnassignedTblExpression,
    M: Default + MapWithoutConflicts<TblExpressionVariable, Expr>,
> TblPartialAssignmentHelper<Expr> for M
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
