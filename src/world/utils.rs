use crate::world::river::config::TEST_RIVER_ROW;

pub(crate) fn is_test_river_row(row: f32) -> bool {
    row == TEST_RIVER_ROW || row == TEST_RIVER_ROW - 1.0
}
