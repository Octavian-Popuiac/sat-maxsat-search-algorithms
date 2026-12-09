"""Validate the final MAXSAT experiment and export comparison tables and plots."""

import csv
import math
import statistics as stats
from bisect import bisect_right
from collections import defaultdict

METHODS = ("nahc", "vna", "msnahc", "msvna", "SA", "GA")


def read_csv(path):
    with path.open(newline="", encoding="utf-8-sig") as file:
        return list(csv.DictReader(file))


def write_csv(path, rows):
    with path.open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def read_clauses(path):
    clauses, clause = [], []
    for line in path.read_text().splitlines():
        line = line.strip()
        if line.startswith("%"):
            break
        if not line or line.startswith(("p", "c")):
            continue
        for literal in map(int, line.split()):
            if literal:
                clause.append((abs(literal) - 1, "1" if literal > 0 else "0"))
            else:
                clauses.append(clause)
                clause = []
    if clause:
        raise ValueError(f"{path}: cláusula sem terminador")
    return clauses


def read_runs(path, method, seeds, n, clauses, budget=None):
    rows = read_csv(path)
    if [(int(r["run"]), int(r["seed"])) for r in rows] != list(enumerate(seeds, 1)):
        raise ValueError(f"{path}: sequência de execuções ou seeds inesperada")

    results = {}
    for row in rows:
        seed, quality, to_best, total = (
            int(row[key]) for key in ("seed", "best_quality", "evaluations_to_best", "total_evaluations")
        )
        assignment = row["best_assignment"]
        if row["algorithm"] != method or len(assignment) != n or set(assignment) - {"0", "1"}:
            raise ValueError(f"{path}: algoritmo ou atribuição inválida na seed {seed}")
        actual = sum(any(assignment[i] == bit for i, bit in clause) for clause in clauses)
        if quality != actual or not 1 <= to_best <= total:
            raise ValueError(f"{path}: qualidade ou contagem inválida na seed {seed}")
        if budget is not None and not (
            (quality == len(clauses) and to_best == total <= budget)
            or (quality < len(clauses) and total == budget)
        ):
            raise ValueError(f"{path}: paragem inconsistente na seed {seed}")
        results[seed] = (quality, to_best, total)
    return results


def read_trajectories(path, method, runs):
    points = defaultdict(list)
    run_numbers = {seed: i for i, seed in enumerate(runs, 1)}
    for row in read_csv(path):
        seed = int(row["seed"])
        if row["algorithm"] != method or int(row["run"]) != run_numbers.get(seed):
            raise ValueError(f"{path}: identificação inválida na trajetória")
        points[seed].append((int(row["evaluations"]), int(row["best_quality"])))
    for seed, (quality, to_best, _) in runs.items():
        trace = points.get(seed, [])
        if (
            not trace or trace[0][0] != 1 or trace[0][1] < 0
            or trace[-1] != (to_best, quality)
            or any(a >= b or q >= r for (a, q), (b, r) in zip(trace, trace[1:]))
        ):
            raise ValueError(f"{path}: trajetória inconsistente na seed {seed}")
    return dict(points)


def describe(instance, method, runs, target):
    qualities = [q for q, _, _ in runs.values()]
    hits = [b for q, b, _ in runs.values() if q == target]
    quartiles = stats.quantiles(qualities, n=4, method="inclusive") if len(qualities) > 1 else [qualities[0]] * 3
    return dict(
        instance=instance, method=method.upper(), target=target, runs=len(runs),
        best=max(qualities), mean=stats.fmean(qualities), median=stats.median(qualities),
        iqr=quartiles[2] - quartiles[0], successes=len(hits),
        median_evaluations_to_optimum=stats.median(hits) if hits else "",
        median_total_evaluations=stats.median(t for _, _, t in runs.values()),
    )


def compare_pair(instance, sa, ga):
    differences = [sa[seed][0] - ga[seed][0] for seed in sa]
    wins = sum(d > 0 for d in differences)
    losses = sum(d < 0 for d in differences)
    n = wins + losses
    p_value = min(1.0, 2 * sum(math.comb(n, k) for k in range(min(wins, losses) + 1)) / 2**n)
    return dict(
        instance=instance, sa_wins=wins, ties=len(differences) - n, ga_wins=losses,
        median_difference=stats.median(differences), p_value=p_value,
    )


def adjust_holm(rows):
    running_max = 0.0
    for i, row in enumerate(sorted(rows, key=lambda row: row["p_value"])):
        running_max = max(running_max, min(1.0, (len(rows) - i) * row["p_value"]))
        row["p_holm"] = running_max


def plot_trajectories(output, data, budget):
    import matplotlib

    matplotlib.use("Agg")
    from matplotlib import pyplot as plt
    from matplotlib.lines import Line2D

    cols = min(3, len(data))
    fig, grid = plt.subplots(math.ceil(len(data) / cols), cols, figsize=(9.0, 2.45 * math.ceil(len(data) / cols)),
                             sharex=True, squeeze=False)
    colors = {"SA": "#126783", "GA": "#a44921"}
    for ax, (instance, (target, methods)) in zip(grid.flat, data.items()):
        for method, points in methods.items():
            traces = [list(zip(*trace)) for trace in points.values()]
            evaluations = sorted({budget, *(e for trace in points.values() for e, _ in trace)})
            medians, lower, upper = [], [], []
            for evaluation in evaluations:
                gaps = [target - q[bisect_right(e, evaluation) - 1] for e, q in traces]
                quartiles = stats.quantiles(gaps, n=4, method="inclusive") if len(gaps) > 1 else gaps * 3
                lower.append(quartiles[0])
                medians.append(quartiles[1])
                upper.append(quartiles[2])
            ax.step(evaluations, medians, where="post", color=colors[method], linewidth=1.6)
            ax.fill_between(evaluations, lower, upper, step="post", color=colors[method], alpha=0.15)
        ax.set(title=instance, xscale="log", xlim=(1, max(2, budget)), ylim=(0, None))
        ax.set_yscale("symlog", linthresh=2)
        ax.grid(axis="y", alpha=0.22)
        ax.tick_params(labelsize=8)
    for ax in list(grid.flat)[len(data):]:
        ax.set_visible(False)
    fig.supxlabel("Objective evaluations (log scale)", y=0.03)
    fig.supylabel("Unsatisfied clauses", x=0.02)
    fig.legend([Line2D([0], [0], color=colors[m], linewidth=2) for m in colors],
               list(colors), loc="upper center", ncol=2, frameon=False)
    fig.subplots_adjust(left=0.10, right=0.98, bottom=0.12, top=0.90, hspace=0.35, wspace=0.28)
    fig.savefig(output / "trajectories.pdf")
    plt.close(fig)


def analyze(args, patterns, algorithms, read_instance):
    paths = {}
    for path in sorted(args.input.glob("*.csv")):
        for method, pattern in patterns.items():
            match = pattern.fullmatch(path.stem)
            if match:
                key = (match[1], method)
                if key in paths:
                    raise ValueError(f"{path}: mais do que uma configuração final para {key}")
                paths[key] = path

    instances = sorted(set(args.instance or [
        f"uf{n}-{i:02}" for n in (20, 100, 250) for i in range(1, 4)
    ]), key=lambda name: (int(name.split("-")[0][2:]), name))
    summary, comparisons, trajectories = [], [], {}
    seeds = range(args.seed, args.seed + args.runs)
    for instance in instances:
        cnf = args.instances_dir / f"{instance}.cnf"
        n, target = read_instance(cnf)
        clauses = read_clauses(cnf)
        if len(clauses) != target:
            raise ValueError(f"{cnf}: contagem de cláusulas diferente do cabeçalho")
        runs, points = {}, {}
        for method in METHODS:
            if method in algorithms:
                path = paths[instance, method]
                runs[method] = read_runs(path, algorithms[method], seeds, n, clauses, args.budget)
                points[method] = read_trajectories(
                    path.with_suffix(".trajectory.csv"), algorithms[method], runs[method]
                )
            else:
                path = args.baselines / f"{method}_{instance}.csv"
                runs[method] = read_runs(path, method, seeds, n, clauses)
            summary.append(describe(instance, method, runs[method], target))
        if any(points["SA"][seed][0] != points["GA"][seed][0] for seed in seeds):
            raise ValueError(f"{instance}: a qualidade inicial por seed difere entre SA e GA")
        comparisons.append(compare_pair(instance, runs["SA"], runs["GA"]))
        trajectories[instance] = (target, points)

    adjust_holm(comparisons)
    output = args.input / "analysis"
    output.mkdir(exist_ok=True)
    write_csv(output / "final_comparison.csv", summary)
    write_csv(output / "paired_sa_ga.csv", comparisons)
    if not args.tables_only:
        plot_trajectories(output, trajectories, args.budget)
    print(f"Validadas {len(summary) * args.runs} execuções e "
          f"{2 * len(instances) * args.runs} trajetórias. Resultados em {output}")
