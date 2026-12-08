use cpu_time::ProcessTime;
use rand::RngExt;
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::helpers::dinamics::dinamics_read;
use crate::helpers::functions::{evaluate, flip_bit, random_assignments};
use crate::structs::{
    ExperimentResult, Formula, GeneticAlgorithmParameters, Individual, LocalSearchResult,
    SearchConfig, SearchResult, SimulatedAnnealingParameters,
};
use std::{
    error::Error,
    fs::File,
    io::{self, BufReader, BufWriter, Write},
};

fn tournament_selection<'a>(
    population: &'a [Individual],
    tournament_size: usize,
    rng: &mut impl Rng,
) -> &'a Individual {
    let mut winner = &population[rng.random_range(0..population.len())];

    for _ in 1..tournament_size {
        let candidate = &population[rng.random_range(0..population.len())];
        if candidate.quality > winner.quality {
            winner = candidate;
        }
    }

    winner
}

fn genetic_algorithm(
    formula: &Formula,
    rng: &mut impl Rng,
    budget: u64,
    ga_params: &GeneticAlgorithmParameters,
    checkpoints: &mut Vec<(u64, usize)>,
) -> (LocalSearchResult, Vec<bool>) {
    let start = ProcessTime::now();
    let clause_count = formula.clauses.len();

    let values = random_assignments(formula.num_variables, rng);
    let quality = evaluate(formula, &values);
    let mut best_quality = quality;
    let mut best_assignment = values.clone();
    let mut evaluations = 1_u64;
    let mut evaluations_to_best = evaluations;
    let mut time_to_best = start.elapsed();

    checkpoints.push((evaluations, best_quality));

    let mut population = vec![Individual { values, quality }];

    while population.len() < ga_params.population_size
        && evaluations < budget
        && best_quality < clause_count
    {
        let values = random_assignments(formula.num_variables, rng);
        let quality = evaluate(formula, &values);
        evaluations += 1;

        if quality > best_quality {
            best_quality = quality;
            best_assignment.copy_from_slice(&values);
            evaluations_to_best = evaluations;
            time_to_best = start.elapsed();
            checkpoints.push((evaluations, best_quality));
        }
        population.push(Individual { values, quality });
    }

    while evaluations < budget && best_quality < clause_count {
        let mut next_population = Vec::with_capacity(ga_params.population_size);

        next_population.push(Individual {
            values: best_assignment.clone(),
            quality: best_quality,
        });

        while next_population.len() < ga_params.population_size
            && evaluations < budget
            && best_quality < clause_count
        {
            let first = tournament_selection(&population, ga_params.tournament_size, rng);
            let second = tournament_selection(&population, ga_params.tournament_size, rng);

            let mut first_child = first.values.clone();
            let mut second_child = second.values.clone();

            if first_child.len() >= 2 {
                let cut = rng.random_range(1..first_child.len());
                first_child[cut..].swap_with_slice(&mut second_child[cut..]);
            }

            for mut values in [first_child, second_child] {
                if next_population.len() == ga_params.population_size
                    || evaluations == budget
                    || best_quality == clause_count
                {
                    break;
                }

                for bit in &mut values {
                    if rng.random_bool(ga_params.mutation_rate) {
                        *bit = !*bit;
                    }
                }

                let quality = evaluate(formula, &values);
                evaluations += 1;

                if quality > best_quality {
                    best_quality = quality;
                    best_assignment.copy_from_slice(&values);
                    evaluations_to_best = evaluations;
                    time_to_best = start.elapsed();
                    checkpoints.push((evaluations, best_quality));
                }
                next_population.push(Individual { values, quality });
            }
        }

        population = next_population;
    }

    (
        LocalSearchResult {
            best_quality,
            total_evaluations: evaluations,
            evaluations_to_best,
            time_to_best,
        },
        best_assignment,
    )
}

fn simulated_annealing(
    formula: &Formula,
    values: &mut Vec<bool>,
    rng: &mut impl Rng,
    budget: u64,
    params: &SimulatedAnnealingParameters,
    checkpoints: &mut Vec<(u64, usize)>,
) -> LocalSearchResult {
    let start = ProcessTime::now();

    let mut actual = evaluate(formula, values);
    let mut best_quality = actual;
    let mut best_assignment = values.clone();

    let mut evaluations = 1_u64;
    let mut evaluations_to_best = evaluations;
    let mut time_to_best = start.elapsed();

    checkpoints.push((evaluations, best_quality));

    let mut temperature = f32::from(params.t_0);
    let alpha = f32::from(params.alpha);
    let k = u64::from(params.k);

    while evaluations < budget && best_quality < formula.clauses.len() && !values.is_empty() {
        let index = rng.random_range(0..values.len());
        flip_bit(values, index);

        let candidate = evaluate(formula, values);
        evaluations += 1;

        let accept = if candidate > actual {
            true
        } else {
            let loss = (actual - candidate) as f64;
            let prob = f64::exp(-loss / f64::from(temperature));
            rng.random::<f64>() < prob
        };

        if accept {
            actual = candidate;

            if actual > best_quality {
                best_quality = actual;
                best_assignment.copy_from_slice(values);
                evaluations_to_best = evaluations;
                time_to_best = start.elapsed();
                checkpoints.push((evaluations, best_quality));
            }
        } else {
            flip_bit(values, index);
        }

        let attempts = evaluations - 1;
        if attempts % k == 0 {
            temperature *= alpha;
        }
    }

    *values = best_assignment;

    LocalSearchResult {
        best_quality: best_quality,
        total_evaluations: evaluations,
        evaluations_to_best,
        time_to_best,
    }
}

fn execute_search(
    formula: &Formula,
    rng: &mut impl Rng,
    budget: u64,
    params: &SearchConfig,
    checkpoints: &mut Vec<(u64, usize)>,
) -> ExperimentResult {
    let (method, search) = match params {
        SearchConfig::SimulatedAnnealing(sa_params) => {
            let start = ProcessTime::now();
            let mut values = random_assignments(formula.num_variables, rng);
            let local =
                simulated_annealing(formula, &mut values, rng, budget, sa_params, checkpoints);
            // local.time_to_best += start.elapsed();
            (
                "simulated_annealing".to_owned(),
                SearchResult::Single {
                    search: local,
                    best_assignment: values,
                    total_time: start.elapsed(),
                },
            )
        }
        SearchConfig::GeneticAlgorithm(ga_params) => {
            let start = ProcessTime::now();
            let (local, best_assignment) =
                genetic_algorithm(formula, rng, budget, ga_params, checkpoints);
            // local.time_to_best += start.elapsed();
            (
                "genetic_algorithm".to_owned(),
                SearchResult::Single {
                    search: local,
                    best_assignment: best_assignment,
                    total_time: start.elapsed(),
                },
            )
        }
    };
    ExperimentResult {
        method: method.to_owned(),
        search,
    }
}

fn run_experiments(
    formula: &Formula,
    runs: u64,
    seed: u64,
    budget: u64,
    output: &mut impl Write,
    trajectory_output: &mut impl Write,
    params: &SearchConfig,
) -> Result<(), Box<dyn Error>> {
    writeln!(
        output,
        "algorithm,run,seed,best_quality,evaluations_to_best,total_evaluations,starts,cpu_to_best_s,cpu_total_s,best_assignment"
    )?;
    writeln!(
        trajectory_output,
        "algorithm,run,seed,evaluations,best_quality"
    )?;

    for run_index in 0..runs {
        let run_seed = seed.checked_add(run_index).ok_or("Seed overflow")?;
        let mut rng = StdRng::seed_from_u64(run_seed);
        let mut checkpoints: Vec<(u64, usize)> = Vec::new();
        let result = execute_search(formula, &mut rng, budget, params, &mut checkpoints);
        result.write_csv(output, run_index + 1, run_seed)?;

        for (evaluations, best_quality) in checkpoints {
            writeln!(
                trajectory_output,
                "{},{},{},{},{}",
                result.method,
                run_index + 1,
                run_seed,
                evaluations,
                best_quality
            )?;
        }
    }

    Ok(())
}

pub fn main_err(mut args: impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    const USAGE: &str = "\
    Usage:
    3 <file.cnf> simulated_annealing <trajectory_output.csv> [runs=30] [seed=0] [budget=10000000] [t_0=1.0] [alpha=0.5] [k=1]
    3 <file.cnf> genetic_algorithm   <trajectory_output.csv> [runs=30] [seed=0] [budget=10000000] [population_size=100] [tournament_size=5] [mutation_rate=0.1]";

    // let mut args = std::env::args().skip(1);
    let path = args.next().ok_or(USAGE)?;
    let algorithm = args.next().ok_or(USAGE)?;
    let trajectory_output_path = args.next().ok_or(USAGE)?;

    let runs: u64 = args.next().unwrap_or_else(|| "30".into()).parse()?;
    let seed: u64 = args.next().unwrap_or_else(|| "0".into()).parse()?;
    let budget: u64 = args.next().unwrap_or_else(|| "10000000".into()).parse()?;

    if runs == 0 || budget == 0 {
        return Err("runs and budget must be positive".into());
    }

    let config = match algorithm.as_str() {
        "simulated_annealing" => {
            let params = SimulatedAnnealingParameters {
                t_0: args.next().unwrap_or_else(|| "1.0".into()).parse()?,
                alpha: args.next().unwrap_or_else(|| "0.5".into()).parse()?,
                k: args.next().unwrap_or_else(|| "1".into()).parse()?,
            };

            if !params.t_0.is_finite() || params.t_0 <= 0.0 {
                return Err("t_0 must be finite and positive".into());
            }
            if !(params.alpha > 0.0 && params.alpha < 1.0) {
                return Err("alpha must be between 0 and 1, exclusive".into());
            }
            if params.k == 0 {
                return Err("k must be positive".into());
            }

            SearchConfig::SimulatedAnnealing(params)
        }
        "genetic_algorithm" => {
            let params = GeneticAlgorithmParameters {
                population_size: args.next().unwrap_or_else(|| "100".into()).parse()?,
                tournament_size: args.next().unwrap_or_else(|| "5".into()).parse()?,
                mutation_rate: args.next().unwrap_or_else(|| "0.1".into()).parse()?,
            };

            if params.population_size < 2 {
                return Err("population_size must be at least 2".into());
            }
            if params.tournament_size == 0 {
                return Err("tournament_size must be positive".into());
            }
            if !(0.0..=1.0).contains(&params.mutation_rate) {
                return Err("mutation_rate must be between 0 and 1, inclusive".into());
            }

            SearchConfig::GeneticAlgorithm(params)
        }
        _ => return Err(format!("Unknown algorithm: {algorithm}\n{USAGE}").into()),
    };

    if args.next().is_some() {
        return Err(format!("Too many arguments\n{USAGE}").into());
    }

    let formula = dinamics_read(BufReader::new(File::open(path)?))?;
    let mut output = BufWriter::new(io::stdout().lock());
    let mut trajectory_output = BufWriter::new(File::create(&trajectory_output_path)?);
    run_experiments(
        &formula,
        runs,
        seed,
        budget,
        &mut output,
        &mut trajectory_output,
        &config,
    )?;
    output.flush()?;
    trajectory_output.flush()?;

    Ok(())
}
