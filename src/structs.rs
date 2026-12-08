use std::time::Duration;

/// A DIMACS literal: zero-based variable index and required truth value.
pub struct Literal {
    pub indice: usize,
    pub positive: bool,
}

/// CNF formula; each inner vector is one disjunction of literals.
pub struct Formula {
    pub num_variables: usize,
    pub clauses: Vec<Vec<Literal>>,
}

/// Parameters for the simulated annealing algorithm.
pub struct SimulatedAnnealingParameters {
    pub t_0: f32,
    pub alpha: f32,
    pub k: u64,
}

/// Parameters for the genetic algorithm.
pub struct GeneticAlgorithmParameters {
    pub population_size: usize,
    pub tournament_size: usize,
    pub mutation_rate: f64,
}

pub enum SearchConfig {
    SimulatedAnnealing(SimulatedAnnealingParameters),
    GeneticAlgorithm(GeneticAlgorithmParameters),
}

/// Represents a single individual in the population, with its variable assignments and quality.
pub struct Individual {
    pub values: Vec<bool>,
    pub quality: usize,
}

/// Best solution across all starts, with counters relative to the whole execution.
pub struct MultistartResult {
    pub best_assignment: Vec<bool>,
    pub best_quality: usize,
    pub total_evaluations: u64,
    pub evaluations_to_best: u64,
    /// Number of local searches started, including the first one.
    pub restarts: u64,
    pub time_to_best: Duration,
    pub total_time: Duration,
}

/// Local-search statistics, shared by NAHC and VNA. The solution is modified in place.
pub struct LocalSearchResult {
    pub best_quality: usize,
    pub total_evaluations: u64,
    pub evaluations_to_best: u64,
    pub time_to_best: Duration,
}

/// Distinguishes a single local search from a complete multistart execution.
pub enum SearchResult {
    Single {
        search: LocalSearchResult,
        best_assignment: Vec<bool>,
        total_time: Duration,
    },
    Multi(MultistartResult),
}

/// Identifies the method and stores the corresponding execution result.
/// Despite the historical name, this wrapper also represents single searches.
pub struct ExperimentResult {
    pub method: String,
    pub search: SearchResult,
}

impl ExperimentResult {
    /// Produces the common CSV representation without copying the assignment.
    pub fn write_csv(
        &self,
        output: &mut impl std::io::Write,
        run: u64,
        seed: u64,
    ) -> std::io::Result<()> {
        let (assignment, quality, to_best, total, starts, cpu_best, cpu_total) = match &self.search
        {
            SearchResult::Single {
                search,
                best_assignment,
                total_time,
            } => (
                best_assignment,
                search.best_quality,
                search.evaluations_to_best,
                search.total_evaluations,
                1,
                search.time_to_best,
                *total_time,
            ),
            SearchResult::Multi(search) => (
                &search.best_assignment,
                search.best_quality,
                search.evaluations_to_best,
                search.total_evaluations,
                search.restarts,
                search.time_to_best,
                search.total_time,
            ),
        };
        write!(
            output,
            "{},{run},{seed},{quality},{to_best},{total},{starts},{:.9},{:.9},",
            self.method,
            cpu_best.as_secs_f64(),
            cpu_total.as_secs_f64()
        )?;
        for &value in assignment {
            write!(output, "{}", u8::from(value))?;
        }
        writeln!(output)
    }
}

/// Enumerates k distinct variable indices in lexicographic order, reusing one vector.
pub struct Combinations {
    n: usize,
    current: Option<Vec<usize>>,
}
impl Combinations {
    pub fn new(n: usize, k: usize) -> Self {
        Self {
            n,
            current: (k > 0 && k <= n).then(|| (0..k).collect()),
        }
    }
    // Returning true from the visitor stops enumeration at the first accepted move.
    pub fn visit(mut self, mut visitor: impl FnMut(&[usize]) -> bool) {
        while let Some(indices) = self.current.as_mut() {
            if visitor(indices) {
                return;
            }
            let k = indices.len();
            let Some(i) = (0..k).rev().find(|&i| indices[i] < self.n - k + i) else {
                return;
            };
            indices[i] += 1;
            for j in i + 1..k {
                indices[j] = indices[j - 1] + 1;
            }
        }
    }
}
