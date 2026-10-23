use crate::error::invalido;
use crate::structs::{Formula, Literal};
use std::{error::Error, io::BufRead};

pub fn dinamics_read(reader: impl BufRead) -> Result<Formula, Box<dyn Error>> {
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
