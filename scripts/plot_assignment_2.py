#!/usr/bin/env python3
"""Generate report tables and figures without modifying the input CSV files.
Requires matplotlib; statistics and CSV handling use the Python standard library.
"""
import argparse
import csv
from pathlib import Path
import statistics as st

METHODS = ('nahc', 'msnahc', 'vna', 'msvna')
LIMITS = {20: 91, 100: 430, 250: 1065}


def write_table(path, rows):
    if not rows:
        return
    with path.with_suffix('.csv').open('w', newline='', encoding='utf-8') as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    def fmt(v):
        return f'{v:.6g}' if isinstance(v, float) else str(v)
    with path.with_suffix('.md').open('w', encoding='utf-8') as f:
        keys = list(rows[0])
        f.write('| ' + ' | '.join(keys) + ' |\n')
        f.write('| ' + ' | '.join(['---'] * len(keys)) + ' |\n')
        for row in rows:
            f.write('| ' + ' | '.join(fmt(row[k]) for k in keys) + ' |\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', type=Path, default=Path('results/assignment_2'))
    parser.add_argument('--output', type=Path, default=Path('results/assignment_2/analysis'))
    parser.add_argument('--expected-runs', type=int, default=30)
    parser.add_argument('--tables-only', action='store_true')
    args = parser.parse_args()
    groups, optima, warnings = {}, [], []
    for path in sorted(args.input.glob('*.csv')):
        with path.open(newline='', encoding='utf-8-sig') as f:
            rows = list(csv.DictReader(f))
        if not rows:
            warnings.append(f'{path.name}: empty file')
            continue
        if 'local_optima' in rows[0]:
            optima.extend(dict(neighbourhood=r['neighbourhood'], k=int(r['k']),
                               local_optima=int(r['local_optima'])) for r in rows)
            continue
        method, instance = path.stem.split('_', 1)
        if method not in METHODS:
            continue
        n = int(instance.split('-')[0].removeprefix('uf'))
        for r in rows:
            for key in ('run', 'seed', 'best_quality', 'evaluations_to_best', 'total_evaluations', 'starts'):
                r[key] = int(r[key])
            for key in ('cpu_to_best_s', 'cpu_total_s'):
                r[key] = float(r[key])
            if r['algorithm'] != method or not 0 <= r['best_quality'] <= LIMITS[n]:
                raise ValueError(f'{path}: invalid algorithm or quality')
            if r['evaluations_to_best'] > r['total_evaluations'] or r['cpu_to_best_s'] > r['cpu_total_s']:
                raise ValueError(f'{path}: inconsistent effort counters')
        if len(rows) != args.expected_runs:
            warnings.append(f'{path.name}: {len(rows)} runs, expected {args.expected_runs}')
        if len({r['run'] for r in rows}) != len(rows) or len({r['seed'] for r in rows}) != len(rows):
            warnings.append(f'{path.name}: repeated run identifiers or seeds')
        groups[instance, method] = (n, rows)
    if not groups:
        raise ValueError(f'No experiment CSV files in {args.input}')
    instances = sorted({i for i, _ in groups}, key=lambda i: (int(i.split('-')[0][2:]), i))
    summary, best = [], []
    for instance in instances:
        for method in METHODS:
            if (instance, method) not in groups:
                warnings.append(f'Missing {method}_{instance}.csv')
                continue
            n, rows = groups[instance, method]
            qualities = [r['best_quality'] for r in rows]
            row = dict(instance=instance, method=method, runs=len(rows), clauses=LIMITS[n],
                       best=max(qualities), mean=st.mean(qualities), median=st.median(qualities),
                       sample_sd=st.stdev(qualities) if len(rows)>1 else 0,
                       success_percent=100*sum(q == LIMITS[n] for q in qualities)/len(rows))
            for key in ('evaluations_to_best', 'total_evaluations', 'cpu_to_best_s', 'cpu_total_s', 'starts'):
                row['mean_'+key] = st.mean(r[key] for r in rows)
                row['median_'+key] = st.median(r[key] for r in rows)
            summary.append(row)
            # Keep quality, evaluations and CPU from the SAME run.
            selected = min(rows, key=lambda r: (-r['best_quality'], r['evaluations_to_best'], r['run']))
            best.append(dict(instance=instance, method=method, **selected))
    args.output.mkdir(parents=True, exist_ok=True)
    write_table(args.output/'summary', summary)
    write_table(args.output/'best_runs', best)
    write_table(args.output/'local_optima', sorted(optima, key=lambda r:(r['neighbourhood'],r['k'])))
    (args.output/'notes.txt').write_text(
        'Best run: highest quality, then fewest evaluations to best, then lowest run number.\n'
        'SD is sample standard deviation. Success means all clauses satisfied.\n'
        'Effort summaries include successful and unsuccessful runs; they are not time-to-optimum estimates.\n'
        'Box plots show all runs, not a trajectory over evaluations.\n' + '\n'.join(warnings), encoding='utf-8')
    for warning in warnings:
        print('WARNING:', warning)
    if not args.tables_only:
        import matplotlib
        matplotlib.use('Agg')
        import matplotlib.pyplot as plt
        plt.rcParams.update({'font.size': 10, 'axes.spines.top': False, 'axes.spines.right': False})
        def save(fig, name):
            fig.tight_layout()
            fig.savefig(args.output/(name+'.png'), dpi=200)
            plt.close(fig)
        for instance in instances:
            available = [m for m in METHODS if (instance,m) in groups]
            fig, axes = plt.subplots(1, 3, figsize=(13, 4))
            for ax, metric, label, log in zip(axes,
                    ('best_quality','evaluations_to_best','cpu_to_best_s'),
                    ('Satisfied clauses','Evaluations to best','CPU to best (s)'), (False,True,True)):
                data = [[r[metric] for r in groups[instance,m][1]] for m in available]
                ax.boxplot(data, tick_labels=[m.upper() for m in available], showmeans=True)
                ax.set_ylabel(label)
                ax.tick_params(axis='x', rotation=25)
                if log and all(v>0 for d in data for v in d):
                    ax.set_yscale('log')
                ax.grid(axis='y', alpha=.25)
                if metric == 'best_quality':
                    ax.axhline(LIMITS[groups[instance,available[0]][0]], ls='--', color='grey', label='All clauses')
                    ax.legend(fontsize=8)
            fig.suptitle(instance)
            save(fig, 'comparison_'+instance)
        fig, ax = plt.subplots(figsize=(12, 4))
        width=.18
        for j, method in enumerate(METHODS):
            values = [next((r['success_percent'] for r in summary if r['instance']==i and r['method']==method), float('nan')) for i in instances]
            ax.bar([x+(j-1.5)*width for x in range(len(instances))], values, width, label=method.upper())
        ax.set_xticks(range(len(instances)), instances, rotation=35)
        ax.set_ylabel('Success (%)'); ax.set_ylim(0,105); ax.legend(ncol=4)
        save(fig, 'success_rates')
        if optima:
            fig, ax = plt.subplots(figsize=(7,4))
            for mode in sorted({r['neighbourhood'] for r in optima}):
                data=sorted((r for r in optima if r['neighbourhood']==mode), key=lambda r:r['k'])
                ax.plot([r['k'] for r in data], [r['local_optima'] for r in data], marker='o', label=mode)
            ax.set_xticks([1,2,3,4]); ax.set_xlabel('Hamming neighbourhood k')
            ax.set_ylabel('Local optima'); ax.legend(); save(fig,'local_optima')
    print(f'Outputs: {args.output.resolve()} ({len(summary)} instance/method groups)')


if __name__ == '__main__':
    main()
