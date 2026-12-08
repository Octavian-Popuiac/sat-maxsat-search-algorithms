#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

runs=30
seed=42
budget=10000000

t0=2
alpha=0.98
k=200

population=200
tournament=3

cargo build --release --locked
mkdir -p results
output_dir=$(mktemp -d results/assignment3_final.XXXXXX)
printf 'Resultados em: %s\n' "$output_dir"

run_test() {
    local instance=$1
    local name=$2
    shift 2

    printf 'A correr %s\n' "$name"
    target/release/Assigments 3 "instances/$instance.cnf" "$1" \
        "$output_dir/$name.trajectory.csv" \
        "$runs" "$seed" "$budget" "${@:2}" > "$output_dir/$name.csv.partial"
    mv "$output_dir/$name.csv.partial" "$output_dir/$name.csv"
}

for size in 20 100 250; do
    # 0.5 expected flips per child, so the per-bit rate is 0.5 / size.
    case "$size" in
        20)  rate=0.025 ;;
        100) rate=0.005 ;;
        250) rate=0.002 ;;
    esac

    for index in 01 02 03; do
        instance="uf$size-$index"
        run_test "$instance" "sa_${instance}_t${t0}_a${alpha}_k${k}" \
            simulated_annealing "$t0" "$alpha" "$k" & sa_pid=$!
        run_test "$instance" "ga_${instance}_p${population}_t${tournament}_m${rate}" \
            genetic_algorithm "$population" "$tournament" "$rate" & ga_pid=$!
        
        failed=0
        wait $sa_pid || failed=1
        wait $ga_pid || failed=1

        if ((failed)); then
            printf 'Erro ao correr os testes para %s\n' "$instance"
            exit 1
        fi
    done
done

printf 'Avaliação final concluída: %s\n' "$output_dir"
