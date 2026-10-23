use crate::{
    helpers::dinamics::dinamics_read,
    structs::{
        Combinations, ExperimentResult, Formula, Literal, LocalSearchResult, MultistartResult,
        SearchResult,
    },
};
use cpu_time::ProcessTime;
use rand::{Rng, RngExt, SeedableRng, rngs::StdRng};
use std::{
    error::Error,
    fs::File,
    io::{self, BufReader, BufWriter, Write},
    time::Duration,
};

/*
 * Creates a vector of false values for the given number of variables.
 */
fn zero_assignments(num_variables: usize) -> Vec<bool> {
    vec![false; num_variables]
}

/*
 * Generates a random assignment of truth values for the given number of variables.
 */
fn random_assignments(num_variables: usize, rng: &mut impl Rng) -> Vec<bool> {
    (0..num_variables).map(|_| rng.random_bool(0.5)).collect()
}

/*
 * Checks if a clause is satisfied by the given variable assignments.
 * Returns true if the clause is satisfied, false otherwise.
 */
fn clause_satisfied(clause: &[Literal], values: &[bool]) -> bool {
    clause
        .iter()
        .any(|literal| values[literal.indice] == literal.positive)
}

/*
 * Evaluates the formula with the given variable assignments.
 * Returns the number of satisfied clauses.
 */
fn evaluate(formula: &Formula, values: &[bool]) -> usize {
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
fn flip_bit(values: &mut [bool], index: usize) {
    values[index] = !values[index];
}

/*
 * Performs the next ascent hill-climbing algorithm on the given formula with the given initial variable assignments.
 * Returns quality, evaluation counts and CPU time to the best solution.
 */
fn next_ascent_hillclimbing(formula: &Formula, values: &mut [bool]) -> LocalSearchResult {
    let start = ProcessTime::now();
    let mut actual = evaluate(formula, values);
    let mut evaluations = 1_u64;
    let mut evaluations_to_best = evaluations;
    let mut time_to_best = start.elapsed();
    // Satisfying every clause certifies global optimality.
    while actual < formula.clauses.len() {
        let mut improved = false;
        for i in 0..values.len() {
            flip_bit(values, i);
            let candidate = evaluate(formula, values);
            evaluations += 1;
            if candidate > actual {
                actual = candidate;
                improved = true;
                evaluations_to_best = evaluations;
                time_to_best = start.elapsed();
                break;
            } else {
                // Rejected moves (including ties) must restore the current solution.
                flip_bit(values, i);
            }
        }
        if !improved {
            break;
        }
    }
    LocalSearchResult {
        best_quality: actual,
        total_evaluations: evaluations,
        evaluations_to_best,
        time_to_best,
    }
}

/*
 * Performs a multi-start next ascent hill-climbing algorithm on the given formula.
 */
fn multistart_nahc(
    formula: &Formula,
    rng: &mut impl Rng,
    max_evaluations: u64,
) -> MultistartResult {
    multistart(formula, rng, max_evaluations, next_ascent_hillclimbing)
}

/// First improvement at exact distances 1, 2 and 3; any improvement resets k to 1.
fn variable_neighbourhood_ascent(formula: &Formula, values: &mut [bool]) -> LocalSearchResult {
    let start = ProcessTime::now();
    let mut result = LocalSearchResult {
        best_quality: evaluate(formula, values),
        total_evaluations: 1,
        evaluations_to_best: 1,
        time_to_best: start.elapsed(),
    };
    let mut k = 1;
    while k <= 3 && result.best_quality < formula.clauses.len() {
        let mut improved = false;
        Combinations::new(values.len(), k).visit(|indices| {
            for &i in indices {
                flip_bit(values, i);
            }
            let candidate = evaluate(formula, values);
            result.total_evaluations += 1;
            if candidate > result.best_quality {
                result.best_quality = candidate;
                result.evaluations_to_best = result.total_evaluations;
                result.time_to_best = start.elapsed();
                improved = true;
            } else {
                for &i in indices {
                    flip_bit(values, i);
                }
            }
            improved
        });
        // A changed solution must be searched again in the smallest neighbourhood.
        k = if improved { 1 } else { k + 1 };
    }
    result
}

/// Shared restart policy: check the budget before a start, never inside local search.
/// Consequently, the final start may take the total beyond the requested budget.
fn multistart(
    formula: &Formula,
    rng: &mut impl Rng,
    max_evaluations: u64,
    search: fn(&Formula, &mut [bool]) -> LocalSearchResult,
) -> MultistartResult {
    assert!(max_evaluations > 0);
    let start = ProcessTime::now();
    let mut result = MultistartResult {
        best_assignment: Vec::new(),
        best_quality: 0,
        total_evaluations: 0,
        evaluations_to_best: 0,
        restarts: 0,
        time_to_best: Duration::ZERO,
        total_time: Duration::ZERO,
    };
    let mut values = zero_assignments(formula.num_variables);
    while result.total_evaluations < max_evaluations {
        for value in &mut values {
            *value = rng.random_bool(0.5);
        }
        let before = result.total_evaluations;
        let time_before = start.elapsed();
        let run = search(formula, &mut values);
        result.total_evaluations += run.total_evaluations;
        result.restarts += 1;
        // Always record the first search, including a possible zero-quality result.
        if result.restarts == 1 || run.best_quality > result.best_quality {
            result.best_quality = run.best_quality;
            result.best_assignment.clone_from(&values);
            // Local counters are offset by the effort of all previous starts.
            result.evaluations_to_best = before + run.evaluations_to_best;
            result.time_to_best = time_before + run.time_to_best;
        }
        if result.best_quality == formula.clauses.len() {
            break;
        }
    }
    result.total_time = start.elapsed();
    result
}

/// Multistart VNA uses the same budget and incumbent rules as multistart NAHC.
fn multistart_vna(formula: &Formula, rng: &mut impl Rng, max_evaluations: u64) -> MultistartResult {
    multistart(formula, rng, max_evaluations, variable_neighbourhood_ascent)
}

/// Counts non-strict local optima (ties allowed) for k=1..4 on 20 variables.
/// cumulative=false means exact distance k; true means distances 1 through k.
/// Cached qualities and XOR masks avoid evaluating the formula for every neighbour.
fn count_local_optima(formula: &Formula, cumulative: bool) -> [u64; 4] {
    assert_eq!(
        formula.num_variables, 20,
        "Exhaustive mode requires 20 variables"
    );
    let n = formula.num_variables;
    let mut values = zero_assignments(n);
    let qualities: Vec<usize> = (0..1_usize << n)
        .map(|state| {
            for (i, value) in values.iter_mut().enumerate() {
                *value = state & (1 << i) != 0;
            }
            evaluate(formula, &values)
        })
        .collect();
    let masks: Vec<Vec<usize>> = (1..=4)
        .map(|k| {
            let mut masks = Vec::new();
            Combinations::new(n, k).visit(|indices| {
                masks.push(indices.iter().fold(0, |mask, &i| mask | (1 << i)));
                false
            });
            masks
        })
        .collect();
    let mut counts = [0; 4];
    for (state, &quality) in qualities.iter().enumerate() {
        let mut local_up_to = true;
        for k in 0..4 {
            let local = !masks[k]
                .iter()
                .any(|&mask| qualities[state ^ mask] > quality);
            local_up_to &= local;
            if if cumulative { local_up_to } else { local } {
                counts[k] += 1;
            }
            if cumulative && !local_up_to {
                break;
            }
        }
    }
    counts
}

/// Runs one method and keeps its concrete result in the corresponding enum variant.
fn execute_search(
    formula: &Formula,
    algorithm: &str,
    rng: &mut impl Rng,
    budget: u64,
) -> Result<ExperimentResult, Box<dyn Error>> {
    let search = match algorithm {
        "msnahc" => SearchResult::Multi(multistart_nahc(formula, rng, budget)),
        "msvna" => SearchResult::Multi(multistart_vna(formula, rng, budget)),
        "nahc" | "vna" => {
            let start = ProcessTime::now();
            let mut values = random_assignments(formula.num_variables, rng);
            let before = start.elapsed();
            let mut local = if algorithm == "nahc" {
                next_ascent_hillclimbing(formula, &mut values)
            } else {
                variable_neighbourhood_ascent(formula, &mut values)
            };
            // Convert local-search time to time since assignment generation began.
            local.time_to_best += before;
            SearchResult::Single {
                search: local,
                best_assignment: values,
                total_time: start.elapsed(),
            }
        }
        _ => {
            return Err(
                "Unknown algorithm: use nahc, msnahc, vna, msvna, optima-exact or optima-up-to"
                    .into(),
            );
        }
    };
    Ok(ExperimentResult {
        method: algorithm.to_owned(),
        search,
    })
}

/// Runs independent seeded executions. CSV export is not included in search timing.
fn run_experiments(
    formula: &Formula,
    algorithm: &str,
    runs: u64,
    seed: u64,
    budget: u64,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    writeln!(
        output,
        "algorithm,run,seed,best_quality,evaluations_to_best,total_evaluations,starts,cpu_to_best_s,cpu_total_s,best_assignment"
    )?;
    for run_index in 0..runs {
        let run_seed = seed.checked_add(run_index).ok_or("Seed overflow")?;
        let mut rng = StdRng::seed_from_u64(run_seed);
        let result = execute_search(formula, algorithm, &mut rng, budget)?;
        result.write_csv(output, run_index + 1, run_seed)?;
    }
    Ok(())
}

/// CNF path, algorithm, number of runs, base seed, multistart budget.
pub fn main_err() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("Usage: <file.cnf> <algorithm> [runs=30] [seed=0] [budget=10000000]")?;
    let algorithm = args.next().ok_or("Missing algorithm")?;
    let runs: u64 = args.next().unwrap_or_else(|| "30".into()).parse()?;
    let seed: u64 = args.next().unwrap_or_else(|| "0".into()).parse()?;
    let budget: u64 = args.next().unwrap_or_else(|| "10000000".into()).parse()?;
    if args.next().is_some() {
        return Err("Too many arguments".into());
    }
    if runs == 0 || budget == 0 {
        return Err("Runs and budget must be positive".into());
    }
    let formula = dinamics_read(BufReader::new(File::open(path)?))?;
    let mut output = BufWriter::new(io::stdout().lock());
    if algorithm == "optima-exact" || algorithm == "optima-up-to" {
        if formula.num_variables != 20 {
            return Err("Optima mode requires 20 variables".into());
        }
        writeln!(output, "neighbourhood,k,local_optima")?;
        for (k, count) in count_local_optima(&formula, algorithm == "optima-up-to")
            .iter()
            .enumerate()
        {
            writeln!(output, "{algorithm},{},{count}", k + 1)?;
        }
    } else {
        run_experiments(&formula, &algorithm, runs, seed, budget, &mut output)?;
    }
    output.flush()?;
    Ok(())
}
