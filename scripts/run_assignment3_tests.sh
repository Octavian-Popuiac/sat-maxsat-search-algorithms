#!/usr/bin/env bash

(
	set -e
	cargo build --release
	
	output_dir=$(mktemp -d results/assignment3_tests.XXXXXX)
	echo "Resultados em: $output_dir"
	
	for file in instances/uf100-*.cnf instances/uf250-*.cnf; do
		instance=${file##*/} 		# Tira o caminho: uf100-03.cnf
		instance=${instance%.cnf} 	# Tira a extensão: uf100-03

		case "$instance" in
			uf20-*) mutation_rates=(0.025 0.05 0.10);;
			uf100-*) mutation_rates=(0.005 0.01 0.02);;
			uf250-*) mutation_rates=(0.002 0.004 0.008);;
		esac
		
		for t0 in 0.5 1.0 2.0; do
			for alpha in 0.90 0.95 0.98;do
				for k in 100 200 400;do
					name="sa_${instance}_t${t0}_a${alpha}_k${k}"
					echo "$name"
					target/release/Assigments 3 "instances/$instance.cnf" \
						simulated_annealing \
						"$output_dir/$name.trajectory.csv" \
						5 0 1000000 "$t0" "$alpha" "$k" \
						> "$output_dir/$name.csv"
				done
			done
		done

		for population in 50 100 200;do
			for tournament in 2 3 5;do
				for rate in "${mutation_rates[@]}";do
					name="ga_${instance}_p${population}_t${tournament}_m${rate}"
					echo "$name"
					target/release/Assigments 3 "instances/$instance.cnf" \
						genetic_algorithm \
						"$output_dir/$name.trajectory.csv" \
						5 0 1000000 "$population" "$tournament" "$rate" \
						> "$output_dir/$name.csv"
				done
			done
		done
	done

	echo "Finish: $output_dir"
		
)
