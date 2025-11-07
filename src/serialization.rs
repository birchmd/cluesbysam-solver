//! Module with data structures representing the constraints (i.e. clues) in a serialized form.
//! This is useful for allowing the user to interact with the program via text input.

use {
    crate::{
        cell::{Cell, CellSet},
        constraint::{CollectionCondition, Constraint, CountingKind, NumericCondition},
    },
    serde::{Deserialize, Serialize},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clue {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    innocent: Option<SerializedCell>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    criminal: Option<SerializedCell>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    unitary: Option<SerializedUnitaryConstraint>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    collection: Option<SerializedCollectionConstraint>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    poly: Option<SerializedPolyConstraint>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    connected: Option<SerializedConnectedConstraint>,
}

impl Clue {
    pub fn new_innocent(cell: &Cell) -> Self {
        Self {
            innocent: Some(SerializedCell {
                value: cell.to_string(),
            }),
            ..Default::default()
        }
    }

    pub fn new_criminal(cell: &Cell) -> Self {
        Self {
            criminal: Some(SerializedCell {
                value: cell.to_string(),
            }),
            ..Default::default()
        }
    }
}

impl TryFrom<Clue> for Constraint {
    type Error = &'static str;

    fn try_from(value: Clue) -> Result<Self, Self::Error> {
        if let Some(cell) = value.innocent {
            return Ok(Self::innocent_cell(cell.try_into()?));
        }

        if let Some(cell) = value.criminal {
            return Ok(Self::criminal_cell(cell.try_into()?));
        }

        if let Some(unitary) = value.unitary {
            return Ok(Self::unitary(
                unitary.set.try_into()?,
                unitary.counting.try_into()?,
                unitary.condition.try_into()?,
            ));
        }

        if let Some(collection) = value.collection {
            return Ok(Self::collection(
                collection.sets.try_into()?,
                collection.counting.try_into()?,
                collection.condition.try_into()?,
            ));
        }

        if let Some(poly) = value.poly {
            let sets: Result<Vec<(CellSet, CountingKind)>, &str> = poly
                .sets
                .into_iter()
                .map(|(set, counting)| Ok((set.try_into()?, counting.try_into()?)))
                .collect();
            return Ok(Self::poly(sets?, poly.condition.try_into()?));
        }

        if let Some(connected) = value.connected {
            let cells: Result<Vec<Cell>, &'static str> = connected
                .cells
                .into_iter()
                .map(|cell| cell.try_into())
                .collect();
            return Ok(Self::connected(cells?, connected.kind.try_into()?));
        }

        Err("Invalid `Clue` construct")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SerializedCell {
    value: String,
}

impl TryFrom<SerializedCell> for Cell {
    type Error = &'static str;

    fn try_from(value: SerializedCell) -> Result<Self, Self::Error> {
        value.value.parse()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedCellList {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    explicit: Option<ExplicitCellList>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    row: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    col: Option<char>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    corners: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    edges: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    neighbors: Option<SerializedCell>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    intersect: Option<Box<[SerializedCellList; 2]>>,
}

impl TryFrom<SerializedCellList> for CellSet {
    type Error = &'static str;

    fn try_from(value: SerializedCellList) -> Result<Self, Self::Error> {
        if let Some(explicit) = value.explicit {
            return explicit.try_into();
        }

        if let Some(row) = value.row {
            if !(1..=5).contains(&row) {
                return Err("Rows are 1-5 inclusive");
            }
            return Ok(Self::row(row - 1));
        }

        if let Some(col) = value.col {
            let n = col
                .to_digit(16)
                .filter(|n| (10..=13).contains(n))
                .ok_or("Columns are A-D inclusive")?;
            return Ok(Self::col(n - 10));
        }

        if let Some(corners) = value.corners
            && corners
        {
            return Ok(Self::corners());
        }

        if let Some(edges) = value.edges
            && edges
        {
            return Ok(Self::edges());
        }

        if let Some(center) = value.neighbors {
            return Ok(Self::neighbors(center.try_into()?));
        }

        if let Some(sets) = value.intersect {
            let [a, b] = *sets;
            let a: Self = a.try_into()?;
            let b: Self = b.try_into()?;
            return Ok(a.intersect(b));
        }

        println!("{value:?}");
        Err("Invalid `SerializedCellList` construct")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedCellSetList {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    explicit: Option<Vec<SerializedCellList>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    rows: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    cols: Option<bool>,
}

impl TryFrom<SerializedCellSetList> for Vec<CellSet> {
    type Error = &'static str;

    fn try_from(value: SerializedCellSetList) -> Result<Self, Self::Error> {
        if let Some(explicit) = value.explicit {
            let sets: Result<Vec<CellSet>, &'static str> =
                explicit.into_iter().map(|ser| ser.try_into()).collect();
            return sets;
        }

        if let Some(rows) = value.rows
            && rows
        {
            return Ok(CellSet::rows());
        }

        if let Some(cols) = value.cols
            && cols
        {
            return Ok(CellSet::cols());
        }

        Err("Invalid `SerializedCellSetList` construct")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExplicitCellList {
    value: String,
}

impl TryFrom<ExplicitCellList> for CellSet {
    type Error = &'static str;

    fn try_from(value: ExplicitCellList) -> Result<Self, Self::Error> {
        value.value.parse()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedNumericCondition {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    equals: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    even: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    odd: Option<bool>,
}

impl TryFrom<SerializedNumericCondition> for NumericCondition {
    type Error = &'static str;

    fn try_from(value: SerializedNumericCondition) -> Result<Self, Self::Error> {
        match (value.equals, value.even, value.odd) {
            (Some(value), None, None) => Ok(Self::Equals(value)),
            (None, Some(true), None) => Ok(Self::Even),
            (None, None, Some(true)) => Ok(Self::Odd),
            _ => Err("Invalid `SerializedNumericCondition` construct"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedCollectionCondition {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    greatest: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    equal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    single_equal: Option<u32>,
}

impl TryFrom<SerializedCollectionCondition> for CollectionCondition {
    type Error = &'static str;

    fn try_from(value: SerializedCollectionCondition) -> Result<Self, Self::Error> {
        match (value.greatest, value.equal, value.single_equal) {
            (Some(value), None, None) => Ok(Self::Greatest(value)),
            (None, Some(true), None) => Ok(Self::Equal),
            (None, None, Some(value)) => Ok(Self::SingleEqual(value)),
            _ => Err("Invalid `SerializedCollectionCondition` construct"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InnocentOrCriminal {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    innocent: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    criminal: Option<bool>,
}

impl TryFrom<InnocentOrCriminal> for CountingKind {
    type Error = &'static str;

    fn try_from(value: InnocentOrCriminal) -> Result<Self, Self::Error> {
        match (value.innocent, value.criminal) {
            (Some(true), None) | (Some(true), Some(false)) => Ok(Self::Innocent),
            (None, Some(true)) | (Some(false), Some(true)) => Ok(Self::Criminal),
            _ => Err("Invalid `InnocentOrCriminal` construct"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedUnitaryConstraint {
    set: SerializedCellList,
    counting: InnocentOrCriminal,
    condition: SerializedNumericCondition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedCollectionConstraint {
    sets: SerializedCellSetList,
    counting: InnocentOrCriminal,
    condition: SerializedCollectionCondition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedPolyConstraint {
    sets: Vec<(SerializedCellList, InnocentOrCriminal)>,
    condition: SerializedCollectionCondition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerializedConnectedConstraint {
    cells: Vec<SerializedCell>,
    kind: InnocentOrCriminal,
}

#[test]
fn test_clues_serialization() {
    // Example: https://cluesbysam.com/s/archive/24256d39d9fd
    let example = include_str!("../res/example.json");
    let clues: Vec<Clue> = serde_json::from_str(example).unwrap();
    let constraints: Result<Vec<Constraint>, &str> =
        clues.into_iter().map(TryInto::try_into).collect();
    let constraints = constraints.unwrap();
    let expected_constraints = vec![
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
    assert_eq!(constraints, expected_constraints);
}
