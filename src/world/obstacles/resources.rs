use bevy::{platform::collections::HashMap, prelude::*};

use crate::world::config::PLAYABLE_HALF_WIDTH;

#[derive(Default, Resource)]
pub(crate) struct BlockedCells(HashMap<i32, Vec<i32>>);

impl BlockedCells {
    pub(crate) fn blocked_at(&self, cell: IVec2) -> bool {
        cell.x.abs() > PLAYABLE_HALF_WIDTH as i32
            || self.0.get(&cell.y).is_some_and(|columns| columns.contains(&cell.x))
    }

    pub(in crate::world) fn insert(&mut self, cell: IVec2) {
        self.0.entry(cell.y).or_default().push(cell.x);
    }

    pub(in crate::world) fn remove_at_z(&mut self, z: i32) {
        self.0.remove(&z);
    }
}
