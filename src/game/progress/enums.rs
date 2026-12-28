use std::fmt;

use super::types::ProgressData;

pub(super) enum SaveResult {
    Saved(ProgressData),
    Unchanged(ProgressData),
    NotSaved(ProgressData),
    Unavailable,
}

pub(in crate::game) enum SavedCounter {
    Available(u32),
    Unavailable,
    NotSaved(u32),
}

impl fmt::Display for SavedCounter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Available(value) => write!(formatter, "{value}"),
            Self::Unavailable => formatter.write_str("unavailable"),
            Self::NotSaved(value) => write!(formatter, "{value} (not saved)"),
        }
    }
}
