use bevy::prelude::*;

use crate::common::traits::EntityName;

#[derive(Component)]
pub(crate) struct Log;

impl EntityName for Log {
    fn entity_name() -> &'static str {
        "Log"
    }
}
