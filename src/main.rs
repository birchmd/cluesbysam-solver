use crate::{
    cell::CellSet,
    constraint::{CollectionCondition, Constraint, CountingKind, NumericCondition},
};

mod cell;
mod constraint;

fn main() {
    // Example: https://cluesbysam.com/s/archive/24256d39d9fd
    // TODO: need to write a way to pass constraints via a text interface or file.
    let constraints = [
        // Initial clues
        Constraint::innocent_cell("B4".parse().unwrap()),
        Constraint::poly(
            vec![
                ("B1,B2,B3,B4".parse().unwrap(), CountingKind::Criminal),
                ("B1,B2,B3,B4".parse().unwrap(), CountingKind::Innocent),
            ],
            CollectionCondition::Greatest(0),
        ),
        // First deduction
        Constraint::criminal_cell("B1".parse().unwrap()),
        Constraint::criminal_cell("B2".parse().unwrap()),
        Constraint::criminal_cell("B3".parse().unwrap()),
        // Clues
        Constraint::collection(
            vec![
                CellSet::neighbors("D2".parse().unwrap()),
                CellSet::neighbors("D5".parse().unwrap()),
            ],
            CountingKind::Innocent,
            CollectionCondition::Equal,
        ),
        Constraint::collection(
            vec![
                "A4,C5".parse().unwrap(),
                "A1,B1,A2".parse().unwrap(),
                "C1,B2,C2".parse().unwrap(),
                "D1,A3".parse().unwrap(),
                "D2,A5".parse().unwrap(),
                "C3,C4,D4".parse().unwrap(),
                "B4,B5".parse().unwrap(),
                "D3,D5".parse().unwrap(),
            ],
            CountingKind::Innocent,
            CollectionCondition::Greatest(0),
        ),
        Constraint::connected(
            vec![
                "A2".parse().unwrap(),
                "A3".parse().unwrap(),
                "A4".parse().unwrap(),
                "A5".parse().unwrap(),
            ],
            CountingKind::Innocent,
        ),
        // Deduction
        Constraint::innocent_cell("A4".parse().unwrap()),
        Constraint::innocent_cell("C5".parse().unwrap()),
        Constraint::criminal_cell("B5".parse().unwrap()),
        // Clues
        Constraint::unitary(
            CellSet::neighbors("C5".parse().unwrap()),
            CountingKind::Innocent,
            NumericCondition::Equals(2),
        ),
        Constraint::collection(
            CellSet::cols(),
            CountingKind::Criminal,
            CollectionCondition::SingleEqual(2),
        ),
        Constraint::unitary(
            CellSet::neighbors("D2".parse().unwrap()),
            CountingKind::Innocent,
            NumericCondition::Equals(2),
        ),
        Constraint::unitary(
            CellSet::neighbors("D2".parse().unwrap()).intersect("C1,D1".parse().unwrap()),
            CountingKind::Innocent,
            NumericCondition::Equals(1),
        ),
        // Deduction
        Constraint::criminal_cell("C3".parse().unwrap()),
        Constraint::criminal_cell("D5".parse().unwrap()),
        // Clues
        Constraint::unitary(
            CellSet::corners(),
            CountingKind::Innocent,
            NumericCondition::Equals(2),
        ),
        Constraint::unitary(
            CellSet::corners().intersect(CellSet::row(4)),
            CountingKind::Innocent,
            NumericCondition::Equals(1),
        ),
        // Deduction
        Constraint::innocent_cell("A5".parse().unwrap()),
        Constraint::criminal_cell("A2".parse().unwrap()),
        Constraint::criminal_cell("D2".parse().unwrap()),
        // Clues
        Constraint::unitary(
            CellSet::edges(),
            CountingKind::Innocent,
            NumericCondition::Equals(6),
        ),
        Constraint::unitary(
            CellSet::edges().intersect(CellSet::neighbors("D2".parse().unwrap())),
            CountingKind::Innocent,
            NumericCondition::Equals(2),
        ),
        // Deduction
        Constraint::innocent_cell("D1".parse().unwrap()),
        Constraint::innocent_cell("D3".parse().unwrap()),
        Constraint::innocent_cell("D4".parse().unwrap()),
        Constraint::criminal_cell("A1".parse().unwrap()),
        Constraint::criminal_cell("C1".parse().unwrap()),
        Constraint::criminal_cell("C2".parse().unwrap()),
        Constraint::criminal_cell("A3".parse().unwrap()),
        Constraint::criminal_cell("C4".parse().unwrap()),
    ];

    let Some(deductions) = constraint::compute_deductions(&constraints) else {
        println!("Inconsistent constraints.");
        return;
    };
    println!("{deductions}");
}
