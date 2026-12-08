# SAT and MAXSAT Search Algorithms

This Rust project brings together three assignments from the Metaheuristics
course at the University of Algarve. The objective is to understand **how
different search strategies trade off solution quality, computational effort
and consistency** on Boolean formulas.

All three assignments read formulas in **DIMACS CNF** format. A clause is
satisfied when at least one of its literals is true. In **SAT**, the goal is
to find an assignment satisfying every clause. In **unweighted MAXSAT**, the
goal is to satisfy as many clauses as possible.

| Assignment                                                       | Study question                                                              | Approach                                                                                                   |
| ---------------------------------------------------------------- | --------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| [1 — Exact SAT search](reports/Assignment_1/assigment_1.pdf)     | Can the formula be satisfied, and how many assignments satisfy it?          | Enumerate the Boolean search space and count satisfying assignments.                                       |
| [2 — Local search for MAXSAT](reports/Assignment_2/Report.pdf)   | How do larger neighbourhoods and restarts affect the solutions found?       | Compare two local searches and their multistart variants, and count local optima on a small instance.      |
| [3 — Metaheuristics for MAXSAT](reports/Assignment_3/Report.pdf) | How do annealing and population-based search perform under a finite budget? | Tune and evaluate simulated annealing and a binary genetic algorithm, then compare them with Assignment 2. |

## Build and run

Use Rust and Cargo with support for Edition 2024 (Rust 1.85 or newer). The
batch experiment scripts require Bash. Run the examples from the repository root.

```sh
cargo build --release --locked
```

The first argument selects the assignment. In the examples below, `--` marks
the end of Cargo's arguments. You can also invoke the compiled executable
directly as `target/release/Assigments` on macOS and Linux.

## Assignment 1 · Exact search for SAT

The first assignment establishes an exact solution method. The program uses a
Boolean vector to enumerate the `2^n` possible truth assignments, where
`n` is the number of variables. It checks each assignment against the
formula and reports the number visited, the number of satisfying assignments
and the elapsed time. The exhaustive count provides a reference for small
instances and illustrates how quickly the search space grows.

```text
1 <file.cnf> [--count-only]
```

```sh
cargo run --release --locked -- 1 instances/hoos.cnf --count-only
```

The example has five variables, so the search visits **32 assignments**.
Omit `--count-only` to print the satisfying assignments as well.
[Assignment 1 report](reports/Assignment_1/assigment_1.pdf)

## Assignment 2 · Local search for MAXSAT

The second assignment uses the number of satisfied clauses as a score.
It studies how the **choice of neighbourhood** and **random restarts** affect
search quality. A local optimum is an assignment with no strictly improving
move in the chosen neighbourhood. Changing that neighbourhood can change
which assignments are local optima.

```text
2 <file.cnf> <algorithm> [runs=30] [seed=0] [budget=10000000]
```

| Algorithm                      | Behaviour                                                                               |
| ------------------------------ | --------------------------------------------------------------------------------------- |
| `nahc`                         | Accepts the first strictly improving one-bit flip.                                      |
| `vna`                          | Tries exact Hamming distances 1, 2 and 3, returning to distance 1 after an improvement. |
| `msnahc`, `msvna`              | Repeat the corresponding search from new random assignments.                            |
| `optima-exact`, `optima-up-to` | Count local optima for exact or cumulative neighbourhoods on 20-variable instances.     |

```sh
cargo run --release --locked -- 2 instances/uf20-01.cnf nahc 1 42
cargo run --release --locked -- 2 instances/uf20-01.cnf optima-up-to
```

The experiment covers nine instances, with three instances of each size.

| Family    | Variables | Clauses per instance |
| --------- | --------: | -------------------: |
| `uf20-*`  |        20 |                   91 |
| `uf100-*` |       100 |                  430 |
| `uf250-*` |       250 |                 1065 |

The reported local-optimum count on `uf20-01` fell from **2,077** for
one-bit moves to **94** when moves of up to four bits were allowed.
Both multistart variants satisfied every clause in all runs on the
20-variable instances. The larger neighbourhoods and the extra starts
also increased the number of evaluations needed.
[Assignment 2 report](reports/Assignment_2/Report.pdf)

NAHC and VNA stop at a local optimum. The multistart routines check the
nominal budget between searches, so the last search can bring the total
above the limit. The optima modes produce a CSV of neighbourhood counts,
while the four search modes produce one row per run.

### Reproduce the baseline experiments

The baseline protocol uses 30 runs per method and instance with seeds 42–71.
The commands below save the four methods to a fresh output directory.

```sh
cargo build --release --locked
mkdir -p results
baseline_dir=$(mktemp -d results/assignment2_baselines.XXXXXX)

for file in instances/uf20-*.cnf instances/uf100-*.cnf instances/uf250-*.cnf; do
  instance=${file##*/}
  instance=${instance%.cnf}
  for algorithm in nahc vna msnahc msvna; do
    target/release/Assigments 2 "$file" "$algorithm" 30 42 10000000 \
      > "$baseline_dir/${algorithm}_${instance}.csv" || exit 1
  done
done
printf 'Baselines saved in %s\n' "$baseline_dir"
```

## Assignment 3 · Stochastic MAXSAT and performance assessment

The third assignment adds two ways to explore beyond a local optimum.
**Simulated annealing (SA)** follows one assignment and can accept moves
that temporarily lower its score. The **binary genetic algorithm (GA)**
maintains a population and generates new assignments through selection,
crossover and mutation. The experiment asks how parameter choices affect
each method and how both compare with the four Assignment 2 baselines.

```text
3 <file.cnf> simulated_annealing <trajectory.csv> [runs=30] [seed=0] [budget=10000000] [t_0=1.0] [alpha=0.5] [k=1]
3 <file.cnf> genetic_algorithm   <trajectory.csv> [runs=30] [seed=0] [budget=10000000] [population_size=100] [tournament_size=5] [mutation_rate=0.1]
```

```sh
mkdir -p results
cargo run --release --locked -- 3 instances/uf20-01.cnf simulated_annealing \
  results/sa-example.trajectory.csv 1 42 1000 2 0.98 200 \
  > results/sa-example.csv
```

SA proposes one-bit flips and applies the Metropolis rule. It multiplies
the temperature by `alpha` after every `k` attempts. GA selects parents
by tournament with replacement, applies one-point crossover and mutates
each bit with probability `mutation_rate`. It keeps one elite in the next
generation.

Both methods stop when they satisfy every clause or use their evaluation
budget. The summary CSV has one row per run and goes to standard output.
The trajectory CSV records the first evaluation and every strict
improvement. Use distinct output paths. Existing files at those paths
can be overwritten.

### Reproduce the pilot and final experiments

The pilot crosses 27 parameter configurations per method on the six 100- and 250-variable instances. Each configuration uses five seeds and at most one million evaluations per run. It creates a new directory under `results/`.

```sh
mkdir -p results
bash scripts/run_assignment3_tests.sh
```

The final evaluation uses the nine instances, seeds 42–71 and up to ten million evaluations per run. SA uses `t_0=2`, `alpha=0.98` and `k=200`. GA uses a population of 200, tournament size 3 and per-bit mutation probability `0.5/n`, where `n` is the number of variables. The script runs both methods in parallel for each instance and creates 18 summary files and 18 trajectory files.

```sh
bash scripts/run_assignment3_final.sh
```

### Analysing generated data

In a local workspace with the analysis scripts available, use Python 3 and Matplotlib for plots. The current Git ignore rules exclude generated results and the Python analysis files, so these files may be absent from a fresh clone.

```sh
pilot_dir="results/assignment3_tests.REPLACE_ME"
final_dir="results/assignment3_final.REPLACE_ME"
baseline_dir="results/assignment2_baselines.REPLACE_ME"

python3 scripts/analyze_assignment3_tests.py "$pilot_dir"
python3 scripts/analyze_assignment3_tests.py "$final_dir" --final --baselines "$baseline_dir"
```

Replace the placeholder directory names with the paths printed by the scripts before running these commands. The final mode also requires `scripts/assignment3_final_analysis.py`. Add `--tables-only` to skip plotting and run without Matplotlib.

The pilot analysis ranks configurations by final quality and produces parameter heatmaps. The final analysis validates assignments and trajectories, exports comparison tables, and plots median best-so-far quality with interquartile bands. The final report compares SA and GA using a seed-paired sign test with Holm correction and compares all six methods descriptively.

In the final experiment, SA satisfied every clause in **147 of 270 runs**,
compared with **80 of 270** for GA. SA was the only method to reach the
optimum on the 250-variable instances. On the 20-variable instances,
multistart NAHC solved every run with fewer median evaluations to the
optimum than SA. The data show why comparing final quality and evaluation
effort together matters. [Assignment 3 report](reports/Assignment_3/assignment_3.pdf)

## Project layout

| Path                                   | Contents                                            |
| -------------------------------------- | --------------------------------------------------- |
| [`src/main.rs`](src/main.rs)           | Dispatches the command line to Assignments 1–3.     |
| [`src/assignments/`](src/assignments/) | Search implementations and experiment entry points. |
| [`src/helpers/`](src/helpers/)         | DIMACS parser and shared MAXSAT operations.         |
| [`src/structs.rs`](src/structs.rs)     | Formula, configuration and result types.            |
| [`instances/`](instances/)             | DIMACS CNF input instances.                         |
| [`scripts/`](scripts/)                 | Experiment runners and local analysis tools.        |
| [`reports/`](reports/)                 | Coursework reports and experimental conclusions.    |
| `results/`                             | Locally generated data and analysis.                |

**Author:** Octavian Popuiac · University of Algarve
