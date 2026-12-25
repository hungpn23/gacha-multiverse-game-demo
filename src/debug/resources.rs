use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct InspectorVisibility {
    pub(super) is_visible: bool,
}
