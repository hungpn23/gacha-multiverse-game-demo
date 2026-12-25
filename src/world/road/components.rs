use bevy::prelude::*;

use crate::common::traits::EntityName;

#[derive(Component)]
pub(crate) struct Car;

impl EntityName for Car {
    fn entity_name() -> &'static str {
        "Car"
    }
}
