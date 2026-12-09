# MAXSAT experiment scripts

Run the commands below from the repository root, the directory containing `Cargo.toml`. To inspect the report data, start with the analysis commands and reuse the existing CSVs. The Bash runners start new experiments.

| Script | Purpose | Input | Output |
|---|---|---|---|
| [run_assignment3_tests.sh](run_assignment3_tests.sh) | Run the Assignment 3 parameter pilot | 100- and 250-variable DIMACS instances | Pilot run and trajectory CSVs |
| [analyze_assignment3_tests.py](analyze_assignment3_tests.py) | Summarize and rank the pilot, or launch final analysis with `--final` | Experiment CSVs and DIMACS instances | Pilot rankings or final analysis files |
| [run_assignment3_final.sh](run_assignment3_final.sh) | Run SA and GA with the selected settings | All nine DIMACS instances | Final run and trajectory CSVs |
| [assignment3_final_analysis.py](assignment3_final_analysis.py) | Validate and compare the final runs | Final SA and GA CSVs, trajectories, Assignment 2 CSVs and DIMACS instances | Comparison tables and a trajectory figure |
| [plot_assignment_2.py](plot_assignment_2.py) | Summarize Assignment 2 and plot its results | Assignment 2 run CSVs and any local-optima CSVs | Summary tables, notes and PNG figures |

```mermaid
flowchart TD
    A["Pilot runner"] --> B["Pilot CSVs"] --> C["Pilot analysis"]
    C --> D["Parameter selection, section 1.3"]
    D -.-> E["Final runner with fixed settings"]
    E --> F["SA and GA CSVs and trajectories"] --> G["Final analysis"]
    H["Assignment 2 run CSVs"] --> G
    H --> I["Assignment 2 analysis"] --> K["Assignment 2 tables and figures"]
    G --> J["Tables 1.2–1.5 and Figure 1.1"]
```

## Requirements

| Task | Requirements |
|---|---|
| Run experiments | Bash, Rust and Cargo, and the `instances/*.cnf` files. The runners build the Rust binary in release mode. |
| Generate tables | Python 3.9 or later and the experiment CSVs. Both Assignment 3 modes also use the DIMACS files. Final analysis additionally needs the Assignment 2 run CSVs and SA/GA trajectories. |
| Generate figures | Matplotlib. Use Matplotlib 3.9 or later for the Assignment 2 box plots, which use `tick_labels`. Install with `python3 -m pip install 'matplotlib>=3.9'` in your Python environment. |

Use `--tables-only` for standard-library-only analysis. The data and some analysis scripts are ignored by Git and may be absent from a fresh clone. The repository's current ignore rules also cover this README. Use `git add -f scripts/README.md` if you want to include it in a commit.

## 1. Run the Assignment 3 pilot

```bash
mkdir -p results
bash scripts/run_assignment3_tests.sh
```

The runner tests all 27 combinations per algorithm on each of the six 100- and 250-variable instances.

| Algorithm | Parameter grid |
|---|---|
| Simulated Annealing (SA) | Initial temperature: 0.5, 1, 2. Cooling multiplier: 0.90, 0.95, 0.98. Attempts per temperature: 100, 200, 400. |
| Genetic Algorithm (GA) | Population: 50, 100, 200. Tournament size: 2, 3, 5. Expected bit flips per child: 0.5, 1, 2. The per-bit mutation probability is expected flips divided by the number of variables. |

Each combination uses seeds **0–4** and up to **1,000,000 objective evaluations per run**. That gives **6 × 27 × 5 = 810 runs per algorithm**. The script prints the new `results/assignment3_tests.XXXXXX/` directory. It writes one summary CSV and one `.trajectory.csv` per instance, algorithm and configuration.

## 2. Analyze the pilot

```bash
python3 scripts/analyze_assignment3_tests.py results/assignment3_tests.BHv9DS
```

Replace the example directory with the path printed by the pilot runner if you have run a new batch. The script reads the parameters from each CSV filename, checks the seeds, budgets and parameter grid, then summarizes and ranks the configurations.

| File in the batch's `analysis/` directory | Use in the report |
|---|---|
| `ranking_por_instancia.csv` | One row per instance and configuration. Use the success counts and mean clauses left unsatisfied to reproduce the comparisons in §1.3. |
| `ranking_global.csv` | Mean and worst rank across all pilot instances. Gives mean ranks of 5.67 for the selected SA setting and 7.17 for the two tied GA settings. |
| `melhores_configuracoes.csv` | Top configurations per algorithm, including ties. Both GA tournament sizes 2 and 3 appear here. The report justifies choosing 3 using the 250-variable pilot results. |
| `*_qualidade.pdf` and `*_sucesso.pdf` | Heatmaps of median clauses left unsatisfied and success rate. |

Within each instance, the ranking prefers fewer median unsatisfied clauses, then a higher success rate, then fewer mean unsatisfied clauses, then fewer median evaluations to the optimum among successful runs. The global ranking sorts by mean rank, then worst rank.

## 3. Run the final Assignment 3 experiment

```bash
bash scripts/run_assignment3_final.sh
```

The runner uses the nine instances with 20, 100 and 250 variables. Each algorithm uses seeds **42–71** and up to **10,000,000 evaluations per run**.

| Algorithm | Settings |
|---|---|
| SA | Initial temperature 2, cooling multiplier 0.98 and 200 attempts per temperature. |
| GA | Population 200, tournament size 3 and per-bit mutation probability `0.5 / n`. This is 0.025, 0.005 or 0.002 for 20, 100 or 250 variables. |

SA and GA run in parallel for each instance. The printed `results/assignment3_final.XXXXXX/` directory contains **18 run CSVs and 18 trajectory CSVs** after a complete batch. A run CSV contains one row per seed. A trajectory CSV records the first evaluation and each strict improvement to the best score.

## 4. Validate and analyze the final experiment

```bash
python3 scripts/analyze_assignment3_tests.py results/assignment3_final.JU49bO \
  --final --baselines results/assignment_2
```

Use the directory from your own final batch when appropriate. The `--final` flag calls `assignment3_final_analysis.py`, which is a module used by the command above.

| Function | What it checks or calculates |
|---|---|
| `read_clauses()`, `read_runs()` | Read the DIMACS clauses, verify the run and seed sequence, and recalculate how many clauses each stored best assignment satisfies. For SA and GA, also check the stopping rule and evaluation budget. |
| `read_trajectories()` | Check that each trace starts at evaluation 1, improves strictly and ends at the recorded best score and evaluation. The analysis also checks that SA and GA have equal starting scores for each seed. |
| `describe()` | Summarize quality and effort for each method and instance. The median evaluations to optimum uses successful runs. The median total evaluations uses all runs. |
| `compare_pair()`, `adjust_holm()` | Compare the best SA and GA scores for each shared seed, compute the exact two-sided sign test and adjust the instance-level values together. |
| `plot_trajectories()` | At each evaluation limit, take the best score available in each run, convert it to clauses left unsatisfied and summarize across the 30 seeds. |

| Output in `analysis/` | Where it appears |
|---|---|
| `final_comparison.csv` | Tables 1.2–1.4. The four baselines are summarized from the original Assignment 2 run CSVs. |
| `paired_sa_ga.csv` | Table 1.5. Contains counts of wins, ties and losses, the median paired difference, the raw `p_value` and the adjusted `p_holm`. |
| `trajectories.pdf` | Figure 1.1. The line shows the median and the shaded area spans the first to third quartile. |

For pilot and final analysis, `--instance uf250-01` restricts the analysis to one instance and can be repeated to select several. In final mode, Holm then adjusts over the selected instances. Use the full batch to reproduce the report. The options `--instances-dir`, `--runs`, `--seed` and `--budget` describe the inputs and expected run settings. Use `--help` to see all options.

### How the quartiles and IQR are calculated

Python's `statistics.quantiles(values, n=4, method="inclusive")` returns **Q1, Q2 and Q3** for the 25th, 50th and 75th percentiles. **IQR = Q3 − Q1** measures the width of the central half of the results.

| Part of the analysis | Values used |
|---|---|
| Pilot CSV | Clauses left unsatisfied at the end of each run, for one configuration and instance. The IQR is descriptive. |
| Final comparison tables | Best number of clauses satisfied in each of the 30 runs, for one algorithm and instance. |
| Trajectory figure | Clauses left unsatisfied at a given evaluation limit, one value per run. The shaded band uses Q1 and Q3 directly. |

For **NAHC on `uf100-01`**, sort the 30 final quality scores. With inclusive interpolation, Q1 is at position 8.25 and Q3 at position 22.75, counting from 1. The 8th and 9th values are both 418, so **Q1 = 418**. The 22nd and 23rd are 421 and 422, so **Q3 = 421.75**. The reported IQR is **3.75 clauses**. The decimal comes from interpolation between whole-number scores.

### How the Holm-adjusted p-value is calculated

```mermaid
flowchart TD
    A["Pair SA and GA by seed"] --> B["Subtract GA score from SA score"]
    B --> C["Count wins, ties and losses"]
    B --> D["Median across all 30 differences"]
    C --> E["Exact two-sided sign test on non-tied pairs"]
    E --> F["Holm adjustment across the nine instances"]
```

For each instance, the sign test asks how likely a win imbalance at least as extreme as the observed one would be if both algorithms were equally likely to win a non-tied pair. In `uf20-03`, SA won all 13 non-tied pairs. Counting both possible directions gives a raw value of **2 × (1/2)¹³ = 0.000244140625**. The 17 ties still contribute to the median difference, which is zero.

Holm controls the chance of at least one false rejection across the set of tests. Sort the nine raw values from smallest to largest, multiply them in order by **9, 8, …, 1**, then retain the largest product seen so far, capped at 1. In the full batch, `uf20-03` is seventh, so its adjusted value is **3 × 0.000244140625 = 0.000732421875**. The report compares `p_holm` with **0.05**. Seven instances pass this threshold, all with more wins for SA.

## 5. Summarize and plot Assignment 2

```bash
python3 scripts/plot_assignment_2.py \
  --input results/assignment_2 \
  --output results/assignment_2/analysis
```

The script reads the run CSVs for NAHC, VNA, MSNAHC and MSVNA. It checks the algorithm, quality and effort fields and warns about missing groups, duplicate seeds or unexpected run counts. Use `--expected-runs` if your batch has a different number of runs from the default 30.

| Output | Contents |
|---|---|
| `summary.csv` and `summary.md` | Best, mean and median quality, sample standard deviation, success percentage and effort summaries. |
| `best_runs.csv` and `best_runs.md` | One actual run per instance and method. Select highest quality, then fewest evaluations to reach it, then lowest run number. |
| `comparison_<instance>.png` | Box plots of quality, evaluations to best and CPU time to best. |
| `success_rates.png` | Bar chart of success percentages. |
| `local_optima.csv`, `local_optima.md` and `local_optima.png` | Local-optima counts by neighbourhood and radius, when the input includes those data. |
| `notes.txt` | Definitions and validation warnings. |

Add `--tables-only` to generate the tables and notes without PNGs. Assignment 3 takes its baseline runs directly from the original Assignment 2 CSVs, so this plotting step is optional for the final comparison.
