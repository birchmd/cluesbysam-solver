use crate::cell::CellSet;

mod cell;

/// Represents a possible assignment of Innocent/Criminal to all cells
/// in the Clues By Sam grid. The number is between `0` and `2^20 - 1`
/// (inclusive). Innocents correspond to 0 bits; criminals to 1; the
/// least significant bit corresponds to the A1 cell, and then following
/// row-major order from there. I.e. `n & 1 > 0` iff A1 is a criminal
/// in the assignment represented by `n`.
#[derive(Debug, Clone, Copy)]
struct State(u32);

impl State {
    fn satisfies(self, constraint: &Constraint) -> bool {
        match constraint {
            Constraint::Innocent(cell) => self.0 & cell.mask() == 0,
            Constraint::Criminal(cell) => self.0 & cell.mask() > 0,
            Constraint::InnocentCount(set, count) => self.count_innocents(set) == *count,
            Constraint::OddInnocents(set) => self.count_innocents(set) % 2 == 1,
            Constraint::CriminalCount(set, count) => self.count_criminals(set) == *count,
            Constraint::RowGreatestInnocents(r) => {
                let x = self.count_innocents(&CellSet::row(*r));
                for i in 0..5 {
                    if i == *r {
                        continue;
                    }
                    let y = self.count_innocents(&CellSet::row(i));
                    if x <= y {
                        return false;
                    }
                }
                true
            }
            Constraint::RowGreatestCriminals(r) => {
                let x = self.count_criminals(&CellSet::row(*r));
                for i in 0..5 {
                    if i == *r {
                        continue;
                    }
                    let y = self.count_criminals(&CellSet::row(i));
                    if x <= y {
                        return false;
                    }
                }
                true
            }
            Constraint::ColGreatestCriminals(c) => {
                let x = self.count_criminals(&CellSet::col(*c));
                for i in 0..4 {
                    if i == *c {
                        continue;
                    }
                    let y = self.count_criminals(&CellSet::col(i));
                    if x <= y {
                        return false;
                    }
                }
                true
            }
            Constraint::GreaterCriminals(set1, set2) => {
                let x = self.count_criminals(set1);
                let y = self.count_criminals(set2);
                y < x
            }
        }
    }

    const fn count_innocents(self, set: &CellSet) -> u32 {
        (self.0 | (!set.0)).count_zeros()
    }

    const fn count_criminals(self, set: &CellSet) -> u32 {
        (self.0 & set.0).count_ones()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Constraint {
    Innocent(cell::Cell),
    Criminal(cell::Cell),
    InnocentCount(cell::CellSet, u32),
    CriminalCount(cell::CellSet, u32),
    OddInnocents(cell::CellSet),
    RowGreatestInnocents(u32),
    RowGreatestCriminals(u32),
    //ColGreatestInnocents(u32),
    ColGreatestCriminals(u32),
    GreaterCriminals(cell::CellSet, cell::CellSet),
}

fn main() {
    let all_states = (0u32..(1 << 20)).map(State);

    // Example: https://cluesbysam.com/s/archive/e7230acdce71
    // TODO: need to write a way to pass constraints via a text interface or file.
    let constraints = [
        // Initial clues
        Constraint::Innocent("B4".parse().unwrap()),
        Constraint::Criminal("C3".parse().unwrap()),
        Constraint::CriminalCount(CellSet::row(2), 3),
        Constraint::RowGreatestCriminals(4),
        // Result of first deduction
        Constraint::Criminal("A5".parse().unwrap()),
        Constraint::Criminal("B5".parse().unwrap()),
        Constraint::Criminal("C5".parse().unwrap()),
        Constraint::Criminal("D5".parse().unwrap()),
        // Next clues
        Constraint::Criminal("D4".parse().unwrap()),
        Constraint::CriminalCount(CellSet::col(3), 4),
        Constraint::InnocentCount(CellSet::neighbors("C2".parse().unwrap()), 3),
        Constraint::InnocentCount(
            CellSet::neighbors("C2".parse().unwrap()).intersect(CellSet::col(1)),
            1,
        ),
        Constraint::GreaterCriminals("A1,A2,B4".parse().unwrap(), "B2,C2".parse().unwrap()),
        // Deduction
        Constraint::Innocent("C1".parse().unwrap()),
        // Clues
        Constraint::Criminal("A3".parse().unwrap()),
        Constraint::CriminalCount(CellSet::neighbors("A2".parse().unwrap()), 4),
        Constraint::InnocentCount(CellSet::neighbors("C3".parse().unwrap()), 3),
        Constraint::InnocentCount(
            CellSet::neighbors("C3".parse().unwrap()).intersect(CellSet::col(1)),
            2,
        ),
        // Deduction
        Constraint::Criminal("A1".parse().unwrap()),
        Constraint::Criminal("B1".parse().unwrap()),
        Constraint::Criminal("A2".parse().unwrap()),
        Constraint::Criminal("D2".parse().unwrap()),
        Constraint::Criminal("C4".parse().unwrap()),
        // Clues
        Constraint::ColGreatestCriminals(0),
        // Deduction
        Constraint::Criminal("A4".parse().unwrap()),
        //Clues
        Constraint::OddInnocents(CellSet::neighbors("C1".parse().unwrap())),
        //Deductions
        Constraint::Criminal("D1".parse().unwrap()),
        Constraint::Innocent("B2".parse().unwrap()),
        Constraint::Criminal("C2".parse().unwrap()),
        Constraint::Criminal("B3".parse().unwrap()),
        Constraint::Innocent("D3".parse().unwrap()),
    ];

    let remaining_states: Vec<State> = all_states
        .filter(|x| constraints.iter().all(|c| x.satisfies(c)))
        .collect();
    if remaining_states.is_empty() {
        println!("Inconsistent constraints!");
        return;
    }

    // From the states that satisfy all the constraints we can see who is a criminal in all
    // states by combining them all via bitwise AND; any remaining 1 bits are known criminals.
    // Similarly we can see who is innocent in all states by combining via bitwise OR; any
    // remaining 0 bits are innocents.
    let known_criminals = remaining_states
        .iter()
        .fold((1u32 << 20) - 1, |acc, state| acc & state.0);
    let known_innocents = remaining_states
        .iter()
        .fold(0u32, |acc, state| acc | state.0);

    for cell in cell::Cell::all() {
        // Skip trivial knowledge.
        if constraints.contains(&Constraint::Innocent(cell))
            || constraints.contains(&Constraint::Criminal(cell))
        {
            continue;
        }

        // Is this cell deduced to be innocent?
        let constraint = Constraint::Innocent(cell);
        if State(known_innocents).satisfies(&constraint) {
            println!("{cell} INNOCENT");
        }

        // Is this cell deduced to be a criminal?
        let constraint = Constraint::Criminal(cell);
        if State(known_criminals).satisfies(&constraint) {
            println!("{cell} CRIMINAL");
        }
    }
}
