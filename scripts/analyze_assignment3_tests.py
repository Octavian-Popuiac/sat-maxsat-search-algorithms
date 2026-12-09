#!/usr/bin/env python3
"""Resume o piloto fatorial do Assignment 3 e gera gráficos para o relatório."""

import argparse
import csv
import math
import re
import statistics as stats
from collections import defaultdict
from pathlib import Path


PATTERNS = {
    "SA": re.compile(r"sa_(uf\d+-\d+)_t([\d.]+)_a([\d.]+)_k(\d+)"),
    "GA": re.compile(r"ga_(uf\d+-\d+)_p(\d+)_t(\d+)_m([\d.]+)"),
}
ALGORITHMS = {"SA": "simulated_annealing", "GA": "genetic_algorithm"}
AXES = {
    "SA": ("Temperatura inicial", "Alpha", "Tentativas por temperatura"),
    "GA": ("População", "Tamanho do torneio", "Flips esperados por filho"),
}


def read_instance(path):
    with path.open(encoding="utf-8") as file:
        for line in file:
            tokens = line.split()
            if tokens[:2] == ["p", "cnf"]:
                return int(tokens[2]), int(tokens[3])
    raise ValueError(f"{path}: cabeçalho DIMACS em falta")


def summarize_file(path, method, instance, config, variables, target, args):
    with path.open(newline="", encoding="utf-8-sig") as file:
        rows = list(csv.DictReader(file))

    expected_seeds = set(range(args.seed, args.seed + args.runs))
    if len(rows) != args.runs or {int(row["seed"]) for row in rows} != expected_seeds:
        raise ValueError(f"{path.name}: esperavam-se {args.runs} execuções com as seeds do piloto")

    gaps, hits, cpu = [], [], []
    for row in rows:
        quality = int(row["best_quality"])
        total = int(row["total_evaluations"])
        to_best = int(row["evaluations_to_best"])
        cpu_total = float(row["cpu_total_s"])
        assignment = row["best_assignment"]
        if (
            row["algorithm"] != ALGORITHMS[method]
            or not 0 <= quality <= target
            or not 1 <= to_best <= total <= args.budget
            or (quality < target and total != args.budget)
            or not math.isfinite(cpu_total)
            or cpu_total < 0
            or len(assignment) != variables
            or set(assignment) - {"0", "1"}
        ):
            raise ValueError(f"{path.name}: dados inconsistentes na seed {row['seed']}")
        gaps.append(target - quality)
        cpu.append(cpu_total)
        if quality == target:
            hits.append(to_best)

    quartiles = stats.quantiles(gaps, n=4, method="inclusive") if len(gaps) > 1 else [gaps[0]] * 3
    return {
        "instance": instance,
        "method": method,
        "config": config,
        "mutation_rate": config[2] / variables if method == "GA" else "",
        "file": path.name,
        "runs": len(rows),
        "target": target,
        "median_quality": target - stats.median(gaps),
        "best_quality": target - min(gaps),
        "median_unsatisfied": stats.median(gaps),
        "mean_unsatisfied": stats.fmean(gaps),
        "iqr_unsatisfied": quartiles[2] - quartiles[0],
        "successes": len(hits),
        "success_rate": len(hits) / len(rows),
        "median_evaluations_to_optimum": stats.median(hits) if hits else None,
        "median_cpu_total_s": stats.median(cpu),
    }


def score(row):
    return (
        row["median_unsatisfied"],
        -row["success_rate"],
        row["mean_unsatisfied"],
        row["median_evaluations_to_optimum"] if row["successes"] else math.inf,
    )


def rank_by_instance(groups):
    rankings = []
    ranks = defaultdict(list)
    for (instance, method), rows in sorted(groups.items()):
        # Configurações empatadas nos critérios recebem a mesma posição.
        previous_score = None
        for position, row in enumerate(sorted(rows, key=score), start=1):
            current_score = score(row)
            if current_score != previous_score:
                rank = position
            previous_score = current_score
            row["rank"] = rank
            rankings.append(row)
            ranks[method, row["config"]].append(rank)

    overall = []
    for (method, config), values in ranks.items():
        overall.append({
            "method": method,
            "config": config,
            "instances": len(values),
            "mean_rank": stats.fmean(values),
            "worst_rank": max(values),
        })
    overall.sort(key=lambda row: (row["method"], row["mean_rank"], row["worst_rank"], row["config"]))
    return rankings, overall


def export_rows(path, rows):
    fields = [key for key in rows[0] if key != "config"]
    fields.extend(("t_0", "alpha", "k", "population", "tournament", "expected_flips"))
    with path.open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=fields)
        writer.writeheader()
        for row in rows:
            data = {key: value for key, value in row.items() if key != "config"}
            names = ("t_0", "alpha", "k") if row["method"] == "SA" else (
                "population", "tournament", "expected_flips"
            )
            data.update(zip(names, row["config"]))
            writer.writerow(data)


def plot_group(plt, output, instance, method, rows):
    axis_names = AXES[method]
    ys, xs, panels = (sorted({row["config"][i] for row in rows}) for i in range(3))
    configs = {row["config"]: row for row in rows}
    figures = [
        ("qualidade", "Mediana de cláusulas por satisfazer", "median_unsatisfied", "Blues_r"),
        ("sucesso", "Taxa de sucesso", "success_rate", "Blues"),
    ]
    for suffix, title, metric, color_map in figures:
        maximum = 1 if metric == "success_rate" else max(1, max(row[metric] for row in rows))
        fig, axes = plt.subplots(
            1, len(panels), figsize=(3.25 * len(panels) + 1.4, 4),
            squeeze=False, layout="constrained",
        )
        for panel, ax in zip(panels, axes[0]):
            grid = [[configs[y, x, panel][metric] for x in xs] for y in ys]
            image = ax.imshow(grid, cmap=color_map, vmin=0, vmax=maximum)
            ax.set(
                title=f"{axis_names[2]} = {panel:g}", xlabel=axis_names[1],
                xticks=range(len(xs)), xticklabels=[f"{x:g}" for x in xs],
                yticks=range(len(ys)), yticklabels=[f"{y:g}" for y in ys],
            )
            for i, y in enumerate(ys):
                for j, x in enumerate(xs):
                    row = configs[y, x, panel]
                    value = grid[i][j]
                    label = f"{row['successes']}/{row['runs']}" if metric == "success_rate" else f"{value:g}"
                    red, green, blue, _ = image.cmap(image.norm(value))
                    luminance = 0.2126 * red + 0.7152 * green + 0.0722 * blue
                    ax.text(j, i, label, ha="center", va="center",
                            color="black" if luminance > 0.55 else "white")
        axes[0][0].set_ylabel(axis_names[0])
        colorbar = fig.colorbar(image, ax=list(axes[0]), shrink=0.8)
        if metric == "success_rate":
            from matplotlib.ticker import PercentFormatter

            colorbar.ax.yaxis.set_major_formatter(PercentFormatter(1))
        fig.suptitle(f"{method} · {instance} · {title}", fontsize=14)
        fig.savefig(output / f"{instance}_{method}_{suffix}.pdf")
        plt.close(fig)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path, help="Pasta dos CSV gerados pelo script de testes")
    parser.add_argument("--instances-dir", type=Path, default=Path("instances"))
    parser.add_argument("--instance", action="append", help="Analisa apenas esta instância. Pode repetir.")
    parser.add_argument("--runs", type=int)
    parser.add_argument("--seed", type=int)
    parser.add_argument("--budget", type=int)
    parser.add_argument("--tables-only", action="store_true")
    parser.add_argument("--final", action="store_true", help="Analisa o lote final com trajetórias.")
    parser.add_argument("--baselines", type=Path, default=Path("results/assignment_2"))
    args = parser.parse_args()
    args.runs = args.runs if args.runs is not None else (30 if args.final else 5)
    args.seed = args.seed if args.seed is not None else (42 if args.final else 0)
    args.budget = args.budget if args.budget is not None else (10_000_000 if args.final else 1_000_000)
    if args.runs < 1 or args.budget < 1 or args.seed < 0:
        parser.error("runs e budget devem ser positivos e seed deve ser não negativa")

    if args.final:
        from assignment3_final_analysis import analyze

        try:
            analyze(args, PATTERNS, ALGORITHMS, read_instance)
        except (OSError, ValueError, KeyError, TypeError, ImportError) as error:
            parser.exit(1, f"Erro: {error}\n")
        return

    groups = defaultdict(list)
    metadata = {}
    try:
        for path in sorted(args.input.glob("*.csv")):
            for method, pattern in PATTERNS.items():
                match = pattern.fullmatch(path.stem)
                if match is None:
                    continue
                instance, a, b, c = match.groups()
                if args.instance and instance not in args.instance:
                    break
                if instance not in metadata:
                    metadata[instance] = read_instance(args.instances_dir / f"{instance}.cnf")
                n, target = metadata[instance]
                config = ((float(a), float(b), int(c)) if method == "SA" else
                          (int(a), int(b), round(float(c) * n, 9)))
                groups[instance, method].append(
                    summarize_file(path, method, instance, config, n, target, args)
                )
                break

        if not groups:
            raise ValueError(f"Sem ficheiros de piloto reconhecidos em {args.input}")
        instances = set(args.instance or [
            cnf.stem for pattern in ("uf100-*.cnf", "uf250-*.cnf")
            for cnf in args.instances_dir.glob(pattern)
        ])
        if set(metadata) != instances:
            raise ValueError(
                f"Instâncias no CSV: {', '.join(sorted(metadata))}. "
                f"Esperadas: {', '.join(sorted(instances))}. "
                "Usa --instance para analisar um subconjunto completo."
            )
        reference = {}
        for instance in sorted(instances):
            for method in PATTERNS:
                rows = groups[instance, method]
                configs = {row["config"] for row in rows}
                if len(rows) != 27 or len(configs) != 27 or any(
                    len({cfg[i] for cfg in configs}) != 3 for i in range(3)
                ):
                    raise ValueError(f"{instance} {method}: esperavam-se 27 combinações distintas (3 × 3 × 3)")
                if configs != reference.setdefault(method, configs):
                    raise ValueError(f"{instance} {method}: grelha diferente da das outras instâncias")

        if not args.tables_only:
            import matplotlib

            matplotlib.use("Agg")
            from matplotlib import pyplot as plt
    except (OSError, ValueError, KeyError, TypeError, ImportError) as error:
        parser.exit(1, f"Erro: {error}\n")

    rankings, overall = rank_by_instance(groups)
    output = args.input / "analysis"
    output.mkdir(exist_ok=True)
    export_rows(output / "ranking_por_instancia.csv", rankings)
    export_rows(output / "ranking_global.csv", overall)

    winners = [row for row in overall if (row["mean_rank"], row["worst_rank"]) == next(
        (best["mean_rank"], best["worst_rank"]) for best in overall if best["method"] == row["method"]
    )]
    export_rows(output / "melhores_configuracoes.csv", winners)
    for row in winners:
        settings = ", ".join(f"{name}={value:g}" for name, value in zip(AXES[row["method"]], row["config"]))
        print(f"{row['method']}: {settings} (posição média {row['mean_rank']:.2f})")

    if not args.tables_only:
        for (instance, method), rows in sorted(groups.items()):
            plot_group(plt, output, instance, method, rows)
    print(f"Resultados em {output}")


if __name__ == "__main__":
    main()
