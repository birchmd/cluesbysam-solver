use {
    crate::cell::{Cell, CellSet},
    std::fmt,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deductions {
    pub innocents: Vec<Cell>,
    pub criminals: Vec<Cell>,
}

impl fmt::Display for Deductions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for cell in &self.innocents {
            writeln!(f, "{cell} INNOCENT")?;
        }
        for cell in &self.criminals {
            writeln!(f, "{cell} CRIMINAL")?;
        }
        Ok(())
    }
}

pub fn compute_deductions(constraints: &[Constraint]) -> Option<Deductions> {
    let all_states = (0u32..(1 << 20)).map(State);

    let remaining_states: Vec<State> = all_states
        .filter(|x| constraints.iter().all(|c| x.satisfies(c)))
        .collect();
    if remaining_states.is_empty() {
        return None;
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

    let mut result = Deductions::default();

    for cell in Cell::all() {
        // Skip trivial knowledge.
        if is_trivial_constraint(constraints, cell) {
            continue;
        }

        // Is this cell deduced to be innocent?
        let constraint = Constraint::innocent_cell(cell);
        if State(known_innocents).satisfies(&constraint) {
            result.innocents.push(cell);
        }

        // Is this cell deduced to be a criminal?
        let constraint = Constraint::criminal_cell(cell);
        if State(known_criminals).satisfies(&constraint) {
            result.criminals.push(cell);
        }
    }

    Some(result)
}

/// Represents a possible assignment of Innocent/Criminal to all cells
/// in the Clues By Sam grid. The number is between `0` and `2^20 - 1`
/// (inclusive). Innocents correspond to 0 bits; criminals to 1; the
/// least significant bit corresponds to the A1 cell, and then following
/// row-major order from there. I.e. `n & 1 > 0` iff A1 is a criminal
/// in the assignment represented by `n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State(u32);

impl State {
    pub fn satisfies(self, constraint: &Constraint) -> bool {
        match constraint {
            Constraint::Atomic(c) => (c.condition.function)(self, c.cell),
            Constraint::Unitary(c) => c.condition.evaluate((c.counting_fn.function)(self, c.set)),
            Constraint::Collection(c) => match c.condition {
                CollectionCondition::Greatest(index) => {
                    let max = (c.counting_fn.function)(self, c.sets[index]);
                    self.is_greatest(c.sets.iter().map(|set| (*set, c.counting_fn)), max, index)
                }
                CollectionCondition::Equal => {
                    self.all_equal(c.sets.iter().map(|set| (*set, c.counting_fn)))
                }
                CollectionCondition::SingleEqual(value) => {
                    self.single_equal(c.sets.iter().map(|set| (*set, c.counting_fn)), value)
                }
            },
            Constraint::Poly(c) => match c.condition {
                CollectionCondition::Greatest(index) => {
                    let max = {
                        let (set, counting_fn) = c.sets_with_counting[index];
                        (counting_fn.function)(self, set)
                    };
                    self.is_greatest(c.sets_with_counting.iter().copied(), max, index)
                }
                CollectionCondition::Equal => self.all_equal(c.sets_with_counting.iter().copied()),
                CollectionCondition::SingleEqual(value) => {
                    self.single_equal(c.sets_with_counting.iter().copied(), value)
                }
            },
            Constraint::Connected(c) => {
                // A set of cells is connected if the only place where they occur is in a single unbroken block.
                c.cells
                    .iter()
                    .skip_while(|cell| self.kind(**cell) != c.kind)
                    .skip_while(|cell| self.kind(**cell) == c.kind)
                    .all(|cell| self.kind(*cell) != c.kind)
            }
        }
    }

    fn is_greatest<I>(self, sets_with_counting: I, max: u32, max_index: usize) -> bool
    where
        I: Iterator<Item = (CellSet, UnitaryCounting)>,
    {
        for (i, (set, counting_fn)) in sets_with_counting.enumerate() {
            if i == max_index {
                continue;
            }
            let value = (counting_fn.function)(self, set);
            if max <= value {
                return false;
            }
        }
        true
    }

    fn all_equal<I>(self, mut sets_with_counting: I) -> bool
    where
        I: Iterator<Item = (CellSet, UnitaryCounting)>,
    {
        let Some((set, counting_fn)) = sets_with_counting.next() else {
            return true;
        };
        let first_value = (counting_fn.function)(self, set);
        sets_with_counting
            .all(|(set, counting_fn)| (counting_fn.function)(self, set) == first_value)
    }

    fn single_equal<I>(self, sets_with_counting: I, value: u32) -> bool
    where
        I: Iterator<Item = (CellSet, UnitaryCounting)>,
    {
        sets_with_counting
            .filter(|(set, counting_fn)| (counting_fn.function)(self, *set) == value)
            .count()
            == 1
    }

    fn kind(self, cell: Cell) -> CountingKind {
        if atomic_is_innocent(self, cell) {
            CountingKind::Innocent
        } else {
            CountingKind::Criminal
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    // single cell
    Atomic(AtomicConstraint),
    // One set of cells
    Unitary(UnitaryConstraint),
    // Comparison between multiple sets of cells
    Collection(CollectionConstraint),
    // Comparison between multiple sets with different counting applied
    Poly(PolyConstraint),
    // Connected-type clues (e.g. "All innocents below Anna are connected")
    Connected(ConnectedConstraint),
}

impl Constraint {
    pub const fn innocent_cell(cell: Cell) -> Self {
        Self::Atomic(AtomicConstraint {
            cell,
            condition: CountingKind::Innocent.as_condition(),
        })
    }

    pub const fn criminal_cell(cell: Cell) -> Self {
        Self::Atomic(AtomicConstraint {
            cell,
            condition: CountingKind::Criminal.as_condition(),
        })
    }

    pub const fn unitary(
        set: CellSet,
        counting: CountingKind,
        condition: NumericCondition,
    ) -> Self {
        Self::Unitary(UnitaryConstraint {
            set,
            counting_fn: counting.as_fn(),
            condition,
        })
    }

    pub const fn collection(
        sets: Vec<CellSet>,
        counting: CountingKind,
        condition: CollectionCondition,
    ) -> Self {
        Self::Collection(CollectionConstraint {
            sets,
            counting_fn: counting.as_fn(),
            condition,
        })
    }

    pub fn poly(sets: Vec<(CellSet, CountingKind)>, condition: CollectionCondition) -> Self {
        let sets_with_counting = sets
            .into_iter()
            .map(|(set, counting)| (set, counting.as_fn()))
            .collect();
        Self::Poly(PolyConstraint {
            sets_with_counting,
            condition,
        })
    }

    pub const fn connected(cells: Vec<Cell>, kind: CountingKind) -> Self {
        Self::Connected(ConnectedConstraint { cells, kind })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountingKind {
    Innocent,
    Criminal,
}

impl CountingKind {
    const fn as_fn(self) -> UnitaryCounting {
        let function = match self {
            Self::Innocent => count_innocents,
            Self::Criminal => count_criminals,
        };
        UnitaryCounting {
            kind: self,
            function,
        }
    }

    const fn as_condition(self) -> AtomicCondition {
        let function = match self {
            Self::Innocent => atomic_is_innocent,
            Self::Criminal => atomic_is_criminal,
        };
        AtomicCondition {
            kind: self,
            function,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericCondition {
    Equals(u32),
    Odd,
    Even,
}

impl NumericCondition {
    fn evaluate(&self, n: u32) -> bool {
        match self {
            Self::Equals(m) => n == *m,
            Self::Odd => n % 2 == 1,
            Self::Even => n % 2 == 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionCondition {
    // The value at the given index is the greatest (strict) in the collection.
    Greatest(usize),
    // All elements of the collection are equal.
    Equal,
    // Only one element in the collection can have the given value.
    SingleEqual(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtomicConstraint {
    cell: Cell,
    condition: AtomicCondition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitaryConstraint {
    set: CellSet,
    counting_fn: UnitaryCounting,
    condition: NumericCondition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionConstraint {
    sets: Vec<CellSet>,
    counting_fn: UnitaryCounting,
    condition: CollectionCondition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolyConstraint {
    sets_with_counting: Vec<(CellSet, UnitaryCounting)>,
    condition: CollectionCondition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectedConstraint {
    cells: Vec<Cell>,
    kind: CountingKind,
}

#[derive(Debug, Copy, Clone, Eq)]
struct AtomicCondition {
    kind: CountingKind,
    function: fn(State, Cell) -> bool,
}

impl PartialEq for AtomicCondition {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}

#[derive(Debug, Copy, Clone, Eq)]
struct UnitaryCounting {
    kind: CountingKind,
    function: fn(State, CellSet) -> u32,
}

impl PartialEq for UnitaryCounting {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}

fn atomic_is_innocent(state: State, cell: Cell) -> bool {
    state.0 & cell.mask() == 0
}

fn atomic_is_criminal(state: State, cell: Cell) -> bool {
    state.0 & cell.mask() > 0
}

fn count_innocents(state: State, set: CellSet) -> u32 {
    (state.0 | (!set.0)).count_zeros()
}

fn count_criminals(state: State, set: CellSet) -> u32 {
    (state.0 & set.0).count_ones()
}

fn is_trivial_constraint(constraints: &[Constraint], cell: Cell) -> bool {
    for c in constraints {
        if let Constraint::Atomic(AtomicConstraint { cell: target, .. }) = c
            && *target == cell
        {
            return true;
        }
    }
    false
}

#[test]
fn test_deductions() {
    fn constraint_to_cell(c: &Constraint) -> Cell {
        let Constraint::Atomic(c) = c else {
            panic!("Must be atomic");
        };
        c.cell
    }

    // Example: https://cluesbysam.com/s/archive/e7230acdce71
    let constraints = [
        // Initial clues
        Constraint::innocent_cell("B4".parse().unwrap()),
        Constraint::criminal_cell("C3".parse().unwrap()),
        Constraint::unitary(
            CellSet::row(2),
            CountingKind::Criminal,
            NumericCondition::Equals(3),
        ),
        Constraint::collection(
            CellSet::rows(),
            CountingKind::Criminal,
            CollectionCondition::Greatest(4),
        ),
        // Result of first deduction
        Constraint::criminal_cell("A5".parse().unwrap()),
        Constraint::criminal_cell("B5".parse().unwrap()),
        Constraint::criminal_cell("C5".parse().unwrap()),
        Constraint::criminal_cell("D5".parse().unwrap()),
        // Next clues
        Constraint::criminal_cell("D4".parse().unwrap()),
        Constraint::unitary(
            CellSet::col(3),
            CountingKind::Criminal,
            NumericCondition::Equals(4),
        ),
        Constraint::unitary(
            CellSet::neighbors("C2".parse().unwrap()),
            CountingKind::Innocent,
            NumericCondition::Equals(3),
        ),
        Constraint::unitary(
            CellSet::neighbors("C2".parse().unwrap()).intersect(CellSet::col(1)),
            CountingKind::Innocent,
            NumericCondition::Equals(1),
        ),
        Constraint::collection(
            vec!["A1,A2,B4".parse().unwrap(), "B2,C2".parse().unwrap()],
            CountingKind::Criminal,
            CollectionCondition::Greatest(0),
        ),
        // Deduction
        Constraint::innocent_cell("C1".parse().unwrap()),
        // Clues
        Constraint::criminal_cell("A3".parse().unwrap()),
        Constraint::unitary(
            CellSet::neighbors("A2".parse().unwrap()),
            CountingKind::Criminal,
            NumericCondition::Equals(4),
        ),
        Constraint::unitary(
            CellSet::neighbors("C3".parse().unwrap()),
            CountingKind::Innocent,
            NumericCondition::Equals(3),
        ),
        Constraint::unitary(
            CellSet::neighbors("C3".parse().unwrap()).intersect(CellSet::col(1)),
            CountingKind::Innocent,
            NumericCondition::Equals(2),
        ),
        // Deduction
        Constraint::criminal_cell("A1".parse().unwrap()),
        Constraint::criminal_cell("B1".parse().unwrap()),
        Constraint::criminal_cell("A2".parse().unwrap()),
        Constraint::criminal_cell("D2".parse().unwrap()),
        Constraint::criminal_cell("C4".parse().unwrap()),
        // Clues
        Constraint::collection(
            CellSet::cols(),
            CountingKind::Criminal,
            CollectionCondition::Greatest(0),
        ),
        // Deduction
        Constraint::criminal_cell("A4".parse().unwrap()),
        //Clues
        Constraint::unitary(
            CellSet::neighbors("C1".parse().unwrap()),
            CountingKind::Innocent,
            NumericCondition::Odd,
        ),
        //Deductions
        Constraint::innocent_cell("B2".parse().unwrap()),
        Constraint::innocent_cell("D3".parse().unwrap()),
        Constraint::criminal_cell("D1".parse().unwrap()),
        Constraint::criminal_cell("C2".parse().unwrap()),
        Constraint::criminal_cell("B3".parse().unwrap()),
    ];

    let deductions = compute_deductions(&constraints[0..4]).unwrap();
    let expected_deductions = Deductions {
        innocents: Vec::new(),
        criminals: constraints[4..8].iter().map(constraint_to_cell).collect(),
    };
    assert_eq!(deductions, expected_deductions);

    let deductions = compute_deductions(&constraints[0..13]).unwrap();
    let expected_deductions = Deductions {
        innocents: vec![constraint_to_cell(&constraints[13])],
        criminals: Vec::new(),
    };
    assert_eq!(deductions, expected_deductions);

    let deductions = compute_deductions(&constraints[0..18]).unwrap();
    let expected_deductions = Deductions {
        innocents: Vec::new(),
        criminals: constraints[18..23].iter().map(constraint_to_cell).collect(),
    };
    assert_eq!(deductions, expected_deductions);

    let deductions = compute_deductions(&constraints[0..24]).unwrap();
    let expected_deductions = Deductions {
        innocents: Vec::new(),
        criminals: vec![constraint_to_cell(&constraints[24])],
    };
    assert_eq!(deductions, expected_deductions);

    let deductions = compute_deductions(&constraints[0..26]).unwrap();
    let expected_deductions = Deductions {
        innocents: constraints[26..28].iter().map(constraint_to_cell).collect(),
        criminals: constraints[28..31].iter().map(constraint_to_cell).collect(),
    };
    assert_eq!(deductions, expected_deductions);
}
