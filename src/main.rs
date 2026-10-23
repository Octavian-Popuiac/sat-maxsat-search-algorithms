mod assignments {
    pub mod assignment_1;
    pub mod assignment_2;
}

mod helpers {
    pub mod dinamics;
}

mod error;
mod structs;

fn main() {
    if let Err(err) = assignments::assignment_2::main_err() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
