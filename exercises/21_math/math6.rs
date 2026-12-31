//! math6 -- "The Power Meter"
//!
//! Hold the button and a meter climbs; let go and you strike. But the meter
//! sticks at full, so anyone patient gets a maximum shot, and gentle taps are
//! impossible to judge.
//!
//! A `Curve` maps a number to a value. `EaseFunction`s are ready-made curves
//! from 0 to 1, and `EasingCurve` stretches one between two values of yours:
//!
//!     let c = EasingCurve::new(10.0, 20.0, EaseFunction::CubicOut);
//!     c.sample_clamped(0.5); // input outside 0..=1 is clamped
//!
//! `CurveExt` (prelude) builds new curves from old ones. `ping_pong()` plays a
//! curve forwards then backwards, `forever()` loops it. Both return a `Result`,
//! because they need a finite domain. A finished curve can be passed around like
//! any value: a function that makes one returns `impl Curve<f32>`.
//!
//! Your mission:
//! * the meter rises 0 to 1 in one second, falls back to 0 in the next, and
//!   repeats for as long as the button is held;
//! * the strike runs from `SOFT` to `HARD` along a `QuadraticIn` ease, so there
//!   is fine control at the gentle end.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/animation/easing_functions.rs

use bevy::prelude::*;

const SOFT: f32 = 2.0;
const HARD: f32 = 18.0;

/// From the seconds that the button has been held to what the meter shows.
fn meter() -> impl Curve<f32> {
    // TODO: this straight curve goes up once, and ends after 1 second. Transform it:
    // up, down, up, down...
    EaseFunction::Linear
}

/// From a meter reading to the speed of the cue ball.
fn strike() -> impl Curve<f32> {
    // TODO: a straight line is too twitchy, and this one only goes from 0 to 1.
    EaseFunction::Linear
}

fn main() {
    for seconds in [0.2, 0.5, 1.0, 1.5] {
        let reading = meter().sample_clamped(seconds);
        println!("meter {reading:.2} -> speed {:.2}", strike().sample_clamped(reading));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_meter_swings() {
        let readings = [
            (0.0, 0.0),
            (0.25, 0.25),
            (1.0, 1.0),
            (1.25, 0.75),
            (2.0, 0.0),
            (2.5, 0.5),
            (7.25, 0.75),
        ];
        for (seconds, expected) in readings {
            let got = meter().sample(seconds);
            let got = got.unwrap_or_else(|| panic!("the meter's curve has no value at {seconds}s"));
            assert!(close(got, expected), "after {seconds}s the meter shows {got}, not {expected}");
        }
    }

    #[test]
    fn the_strike_is_eased() {
        for (reading, expected) in [(0.0, SOFT), (0.25, 3.0), (0.5, 6.0), (1.0, HARD)] {
            let got = strike().sample_clamped(reading);
            assert!(close(got, expected), "reading {reading}: speed {got}, expected {expected}");
        }
    }

    #[test]
    fn a_broken_meter_cannot_overcharge() {
        assert!(close(strike().sample_clamped(3.0), HARD), "never harder than HARD");
        assert!(close(strike().sample_clamped(-1.0), SOFT), "never softer than SOFT");
    }
}
