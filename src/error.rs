use std::fmt;

/// Named refusal. A refused call returns one reason and no refine record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DemandError {
    /// Grid side is 0.
    BadGrid { side: usize },
    /// A cell index is outside the grid.
    IndexOutOfRange { index: usize, cells: usize },
    /// A named tile was left coarse.
    NamedCoarse { index: usize },
    /// An unnamed tile was refined.
    UnnamedRefined { index: usize },
    /// Demand indices are not strictly increasing unique values.
    DemandNotCanonical,
    /// Observe tape bytes do not match the expected SHA-256.
    TapeDigest { got: String, expected: String },
    /// Observe tape length is not 20736 records of 40 bytes.
    TapeLength { bytes: usize },
    /// Observe tape could not be read.
    TapeIo { path: String },
    /// Seed or tick is outside the tape layout.
    TapeIndex { seed: usize, tick: u64 },
}

impl fmt::Display for DemandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DemandError::BadGrid { side } => write!(f, "grid side {side} is not usable"),
            DemandError::IndexOutOfRange { index, cells } => {
                write!(f, "cell index {index} is outside 0..{cells}")
            }
            DemandError::NamedCoarse { index } => {
                write!(f, "named tile {index} stayed coarse")
            }
            DemandError::UnnamedRefined { index } => {
                write!(f, "unnamed tile {index} was refined")
            }
            DemandError::DemandNotCanonical => {
                write!(f, "demand indices are not canonical")
            }
            DemandError::TapeDigest { got, expected } => {
                write!(f, "observe tape sha256 {got} != {expected}")
            }
            DemandError::TapeLength { bytes } => {
                write!(f, "observe tape length {bytes} is not 20736 * 40")
            }
            DemandError::TapeIo { path } => write!(f, "could not read observe tape {path}"),
            DemandError::TapeIndex { seed, tick } => {
                write!(f, "seed {seed} tick {tick} is outside the observe tape")
            }
        }
    }
}

impl std::error::Error for DemandError {}
