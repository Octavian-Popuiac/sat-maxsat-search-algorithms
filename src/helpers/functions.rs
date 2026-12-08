use crate::structs::{Formula, Literal};
use rand::{Rng, RngExt};

/*
 * Creates a vector of false values for the given number of variables.
 */
pub fn zero_assignments(num_variables: usize) -> Vec<bool> {
    vec![false; num_variables]
}

/*
 * Generates a random assignment of truth values for the given number of variables.
 */
pub fn random_assignments(num_variables: usize, rng: &mut impl Rng) -> Vec<bool> {
    (0..num_variables).map(|_| rng.random_bool(0.5)).collect()
}

/*
 * Checks if a clause is satisfied by the given variable assignments.
 * Returns true if the clause is satisfied, false otherwise.
 */
pub fn clause_satisfied(clause: &[Literal], values: &[bool]) -> bool {
    clause
        .iter()
        .any(|literal| values[literal.indice] == literal.positive)
}

/*
 * Evaluates the formula with the given variable assignments.
 * Returns the number of satisfied clauses.
 */
pub fn evaluate(formula: &Formula, values: &[bool]) -> usize {
    formula
        .clauses
        .iter()
        .filter(|clause| clause_satisfied(clause, values))
        .count()
}

/*
 * Flips the value of the bit at the given index in the vector.
 * Modifies the vector in place.
 */
pub fn flip_bit(values: &mut [bool], index: usize) {
    values[index] = !values[index];
}
