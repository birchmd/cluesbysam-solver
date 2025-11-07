use {clap::Parser, std::fs};

mod cell;
mod constraint;
mod serialization;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    constraints_path: String,
}

fn main() {
    let Args { constraints_path } = Args::parse();

    let constraints_str = match fs::read_to_string(&constraints_path) {
        Ok(constraints_str) => constraints_str,
        Err(e) => {
            println!("Failed to read provided path {constraints_path}. Reason: {e:?}");
            return;
        }
    };

    let mut serialized_constraints: Vec<serialization::Clue> =
        match serde_json::from_str(&constraints_str) {
            Ok(serialized_constraints) => serialized_constraints,
            Err(e) => {
                println!("Failed to parse provided path {constraints_path}. Reason: {e:?}");
                return;
            }
        };

    let constraints: Result<Vec<constraint::Constraint>, &str> = serialized_constraints
        .iter()
        .cloned()
        .map(TryFrom::try_from)
        .collect();
    let constraints = match constraints {
        Ok(constraints) => constraints,
        Err(e) => {
            println!("Failed to parse provided path {constraints_path}. Reason: {e}");
            return;
        }
    };

    let Some(deductions) = constraint::compute_deductions(&constraints) else {
        println!("Inconsistent constraints.");
        return;
    };

    for cell in &deductions.innocents {
        serialized_constraints.push(serialization::Clue::new_innocent(cell));
    }
    for cell in &deductions.criminals {
        serialized_constraints.push(serialization::Clue::new_criminal(cell));
    }

    if let Ok(new_constraints) = serde_json::to_string_pretty(&serialized_constraints)
        && let Err(e) = fs::write(&constraints_path, new_constraints)
    {
        println!("Warn: failed to update provided path {constraints_path}. Reason: {e}");
    }

    println!("{deductions}");
}
