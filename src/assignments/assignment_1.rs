use std::{
    error::Error,
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Write},
    time::Instant,
};

struct Literal {
    indice: usize,
    positive: bool,
}
struct Formula {
    num_variables: usize,
    clauses: Vec<Vec<Literal>>,
}

fn invalido(mensagem: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, mensagem.into())
}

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

fn dinamics_read(reader: impl BufRead) -> Result<Formula, Box<dyn Error>> {
    let mut header = None;
    let mut clauses = Vec::new();
    let mut actual = Vec::new();

    for (number, line) in reader.lines().enumerate() {
        let line = line?;
        let line = line.trim();

        if line.is_empty() || line.starts_with('c') {
            continue;
        }

        if line == "%" {
            break;
        }

        let fields: Vec<&str> = line.split_whitespace().collect();

        if fields[0] == "p" {
            if header.is_some() || fields.len() != 4 || fields[1] != "cnf" {
                return Err(invalido(format!(
                    "Line {}: Invalid header, expected 'p cnf <num_variables> <num_clauses>'",
                    number + 1
                ))
                .into());
            }
            header = Some((fields[2].parse::<usize>()?, fields[3].parse::<usize>()?));
            continue;
        }

        let (n, m) = header.ok_or_else(|| {
            invalido("Missing header, expected 'p cnf <num_variables> <num_clauses>'")
        })?;

        for field in fields {
            let literal: i64 = field.parse().map_err(|_| {
                invalido(format!(
                    "Line {}: Invalid literal '{}', expected an integer",
                    number + 1,
                    field
                ))
            })?;

            if literal == 0 {
                clauses.push(std::mem::take(&mut actual));
                if clauses.len() > m {
                    return Err(invalido("Too many clauses, expected at most {m}").into());
                }
            } else {
                let var = usize::try_from(literal.unsigned_abs())?;
                if var > n {
                    return Err(invalido(
                        "Variable index {var} exceeds the number of variables {n}",
                    )
                    .into());
                }

                actual.push(Literal {
                    indice: var - 1,
                    positive: literal > 0,
                });
            }
        }
    }

    let (n, m) = header.ok_or_else(|| {
        invalido("Missing header, expected 'p cnf <num_variables> <num_clauses>'")
    })?;

    if !actual.is_empty() {
        return Err(invalido("Last clause does not end with a 0").into());
    }

    if clauses.len() != m {
        return Err(invalido(format!(
            "Number of clauses ({}) does not match the header ({m})",
            clauses.len()
        ))
        .into());
    }

    Ok(Formula {
        num_variables: n,
        clauses,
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
