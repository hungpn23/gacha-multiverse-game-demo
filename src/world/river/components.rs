use bevy::prelude::*;

use super::config::{LOG_FLOAT_CENTER_Y, LOG_LANDING_DIP, LOG_LANDING_DIP_DURATION, LOG_LANDING_RECOVERY_DURATION};
use crate::common::traits::EntityName;

#[derive(Component)]
pub(crate) struct Log {
    pub(crate) velocity_x: f32,
    landing: Option<LogLanding>,
}

struct LogLanding {
    start_y: f32,
    elapsed: f32,
}

impl Log {
    pub(super) fn new(velocity_x: f32) -> Self {
        Self {
            velocity_x,
            landing: None,
        }
    }

    pub(crate) fn on_player_landed(&mut self, current_y: f32) {
        self.landing = Some(LogLanding {
            start_y: current_y,
            elapsed: 0.0,
        });
    }

    pub(super) fn update_landing_dip(&mut self, delta_time: f32, transf: &mut Transform) {
        if let Some(landing) = &mut self.landing {
            landing.elapsed += delta_time;

            let lowest_y = LOG_FLOAT_CENTER_Y - LOG_LANDING_DIP;

            if landing.elapsed >= LOG_LANDING_DIP_DURATION + LOG_LANDING_RECOVERY_DURATION {
                transf.translation.y = LOG_FLOAT_CENTER_Y;
                self.landing = None;
            } else if landing.elapsed <= LOG_LANDING_DIP_DURATION {
                let progress = landing.elapsed / LOG_LANDING_DIP_DURATION;

                transf.translation.y =
                    EasingCurve::new(landing.start_y, lowest_y, EaseFunction::SineInOut).sample_clamped(progress);
            } else {
                let progress = (landing.elapsed - LOG_LANDING_DIP_DURATION) / LOG_LANDING_RECOVERY_DURATION;

                transf.translation.y =
                    EasingCurve::new(lowest_y, LOG_FLOAT_CENTER_Y, EaseFunction::SineInOut).sample_clamped(progress);
            }
        }
    }
}

impl EntityName for Log {
    fn entity_name() -> &'static str {
        "Log"
    }
}
