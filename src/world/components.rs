use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowKind {
    Grass,
    Road,
    Rail,
    River,
}
