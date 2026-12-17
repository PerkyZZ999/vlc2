//! Playback commands shared by shortcuts and panel controls (D-065).

use crate::settings::Rows;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Opening {
    #[default]
    Play,
    Pause,
    Append,
}

#[derive(Default)]
pub(super) struct OpenPolicy {
    append: bool,
    pause: bool,
}

impl OpenPolicy {
    pub(super) fn from_rows(rows: &Rows) -> Self {
        Self {
            append: rows.on("library/opening-files/add-to-the-playlist-instead-of-replacing-it", false),
            pause: !rows.on("playback/startup/start-playing-as-soon-as-a-file-opens", true),
        }
    }

    pub(super) fn action(&self, idle: bool) -> Opening {
        if !idle && self.append {
            Opening::Append
        } else if self.pause {
            Opening::Pause
        } else {
            Opening::Play
        }
    }
}

pub(super) fn step_speed(speed: f64, direction: i32) -> f64 {
    (((speed + f64::from(direction) * 0.1) * 20.).round() / 20.).clamp(0.25, 2.)
}

pub(super) fn delay_ms(position: f64) -> f64 {
    ((position * 2. - 1.) * 10000. + 0.5).floor()
}

pub(super) fn step_delay(position: f64, seconds: f64) -> f64 {
    let millis = (delay_ms(position) + seconds * 1000.).round().clamp(-10000., 10000.);
    (millis / 10000. + 1.) / 2.
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(super) enum Loop {
    #[default]
    Off = 0,
    Start = 1,
    End = 2,
}

impl Loop {
    pub(super) fn advance(self) -> Self {
        match self {
            Self::Off => Self::Start,
            Self::Start => Self::End,
            Self::End => Self::Off,
        }
    }

    pub(super) fn apply(self, position: f64, mut send: impl FnMut(&str, &str)) {
        match self {
            Self::Start => send("ab-loop-a", &position.to_string()),
            Self::End => send("ab-loop-b", &position.to_string()),
            Self::Off => {
                send("ab-loop-a", "no");
                send("ab-loop-b", "no");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_pauses_only_when_replacing_the_queue() {
        let rows: Rows = serde_json::from_value(serde_json::json!({
            "library/opening-files/add-to-the-playlist-instead-of-replacing-it":true,
            "playback/startup/start-playing-as-soon-as-a-file-opens":false,
        }))
        .unwrap();
        assert_eq!(OpenPolicy::from_rows(&rows).action(false), Opening::Append);
        assert_eq!(OpenPolicy::from_rows(&rows).action(true), Opening::Pause);
        assert_eq!(OpenPolicy::default().action(false), Opening::Play);
    }

    #[test]
    fn delay_steps_are_millisecond_accurate_and_capped_at_ten_seconds() {
        assert_eq!(delay_ms(step_delay(0.5, 0.05)), 50.);
        assert_eq!(delay_ms(step_delay(step_delay(0.5, -0.05), -0.05)), -100.);
        assert_eq!(step_delay(1., 0.05), 1.);
        assert_eq!(step_delay(0., -0.05), 0.);
    }

    #[test]
    fn speed_moves_by_tenths_within_the_panel_range() {
        assert_eq!(step_speed(1., 1), 1.1);
        assert_eq!(step_speed(1., -1), 0.9);
        assert_eq!(step_speed(1.95, 1), 2.);
        assert_eq!(step_speed(0.3, -1), 0.25);
    }

    #[test]
    fn loop_marks_both_positions_then_clears_both() {
        let mut state = Loop::Off;
        let mut commands = Vec::new();
        for position in [1.5, 4.75, 6.] {
            state = state.advance();
            state.apply(position, |name, value| commands.push(format!("{name}={value}")));
        }
        assert_eq!(state, Loop::Off);
        assert_eq!(commands, ["ab-loop-a=1.5", "ab-loop-b=4.75", "ab-loop-a=no", "ab-loop-b=no"]);
    }
}
