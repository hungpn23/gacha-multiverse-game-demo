use bevy::prelude::*;

use crate::common::traits::EntityName;

#[derive(Component)]
pub(crate) struct Vehicle;

impl EntityName for Vehicle {
    fn entity_name() -> &'static str {
        "Vehicle"
    }
}
