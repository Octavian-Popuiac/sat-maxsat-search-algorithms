mod assignments {
    pub mod assignment_1;
    pub mod assignment_2;
    pub mod assignment_3;
}

mod helpers {
    pub mod dinamics;
    pub mod functions;
}

mod error;
mod structs;

fn main() {
    let mut args = std::env::args();
    args.next(); // Skip the first argument (the program name)
    let assignments_number: u8 = args
        .next()
        .expect("Please provide the assignment number (1, 2, or 3) as an argument.")
        .parse()
        .expect("Assignment number must be a valid integer.");

    let result: Result<(), Box<dyn std::error::Error>> = match assignments_number {
        1 => assignments::assignment_1::main_err(args),
        2 => assignments::assignment_2::main_err(args),
        3 => assignments::assignment_3::main_err(args),
        _ => {
            eprintln!("Invalid assignment number. Please provide 1, 2, or 3.");
            std::process::exit(1);
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
