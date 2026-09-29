mod assignments {
    pub mod assignment_1;
}

fn main() {
    if let Err(err) = assignments::assignment_1::main_err() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
