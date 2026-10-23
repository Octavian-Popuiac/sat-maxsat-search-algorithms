use std::{
    error::Error,
    fs::File,
    io::{self, BufReader, BufWriter, Write},
    time::Instant,
};

use crate::error::invalido;
use crate::helpers::dinamics::dinamics_read;
use crate::structs::Formula;

fn enumerate_formula(
    formula: &Formula,
    output: &mut impl Write,
    list: bool,
) -> io::Result<(u128, u128)> {
    let mut values = vec![false; formula.num_variables];
    let (mut visited, mut solutions) = (0_u128, 0_u128);
    loop {
        visited = visited
            .checked_add(1)
            .ok_or_else(|| invalido("Exceeded u128 limit for visited assignments"))?;
        if satisfies(formula, &values) {
            solutions = solutions
                .checked_add(1)
                .ok_or_else(|| invalido("Exceeded u128 limit for solutions"))?;
            if list {
                write!(output, "v")?;
                for (i, value) in values.iter().enumerate() {
                    write!(output, " {}{}", if *value { "" } else { "-" }, i + 1)?;
                }
                writeln!(output, " 0")?;
            }
        }
        if !next(&mut values) {
            break;
        }
    }
    Ok((visited, solutions))
}

fn next(values: &mut [bool]) -> bool {
    for value in values {
        *value = !*value;
        if *value {
            return true;
        }
    }
    false
}

fn satisfies(formula: &Formula, values: &[bool]) -> bool {
    formula.clauses.iter().all(|clausule| {
        clausule
            .iter()
            .any(|literal| values[literal.indice] == literal.positive)
    })
}

pub fn main_err() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);

    let path = args
        .next()
        .ok_or("Use: cargo run --release -- <path-to-input-file> [--count-only]")?;

    let list =
        match args.next().as_deref() {
            None => true,
            Some("--count-only") => false,
            Some(_) => return Err(
                "Unknown argument. Use: cargo run --release -- <path-to-input-file> [--count-only]"
                    .into(),
            ),
        };

    if args.next().is_some() {
        return Err(
            "Too many arguments. Use: cargo run --release -- <path-to-input-file> [--count-only]"
                .into(),
        );
    }

    let formula = dinamics_read(BufReader::new(File::open(&path)?))?;

    let mut output = BufWriter::new(io::stdout().lock());
    writeln!(output, "c File: {path}")?;
    writeln!(
        output,
        "c Number of variables: {} | Number of clauses: {}",
        formula.num_variables,
        formula.clauses.len()
    )?;
    output.flush()?;

    let start = Instant::now();
    let (visited, solutions) = enumerate_formula(&formula, &mut output, list)?;
    output.flush()?;
    let seconds = start.elapsed().as_secs_f64();
    writeln!(output, "c Visited assignments: {visited}")?;
    writeln!(output, "c Solutions found: {solutions}")?;
    writeln!(output, "c Time taken: {seconds:.6} seconds")?;
    output.flush()?;

    Ok(())
}
