//! math7 -- "The Scoreboard"
//!
//! Final night of the Red v. Blue tournament. Over the table hangs a lamp that
//! should glow in a blend of the team colours, leaning towards whoever has
//! scored more, and a "POINT!" banner that should flicker out. Both are dead.
//!
//! A `Color` remembers which colour space it is in. Blending raw sRGB numbers
//! looks muddy; `Oklaba` is built so that halfway LOOKS halfway:
//!
//!     let a = Oklaba::from(Color::WHITE);        // convert into a space
//!     let b = Oklaba::from(Color::BLACK);
//!     let grey: Color = a.mix(&b, 0.25).into();  // a quarter of the way to b
//!     let ghost = grey.with_alpha(0.5);          // same colour, see-through
//!
//! Your mission, in `update_scoreboard`:
//! * lamp: an Oklab mix from `RED` to `BLUE`, by Blue's share of all points
//!   (an even mix while the score is 0-0);
//! * banner: keeps its colour, with alpha going from 1 to 0 over `FADE_SECONDS`
//!   along `EaseFunction::BounceOut` (it flickers), then staying at 0.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/color/index.html

use bevy::prelude::*;

const RED: Color = Color::srgb(0.9, 0.1, 0.1);
const BLUE: Color = Color::srgb(0.1, 0.3, 0.9);
const FADE_SECONDS: f32 = 2.0;

#[derive(Resource)]
struct Score {
    red: u32,
    blue: u32,
    /// Seconds since the last point.
    age: f32,
}

#[derive(Component)]
struct Lamp(Color);

#[derive(Component)]
struct Banner(Color);

fn update_scoreboard(
    score: Res<Score>,
    mut lamps: Query<&mut Lamp>,
    mut banners: Query<&mut Banner>,
) {
    // TODO: colour every lamp and fade every banner.
    let total = score.red + score.blue;
    let share = if total == 0 {
        0.5
    } else {
        score.blue as f32 / total as f32
    };
    let blend = Oklaba::from(RED).mix(&Oklaba::from(BLUE), share);
    for mut lamp in &mut lamps {
        lamp.0 = blend.into();
    }

    let fade = EasingCurve::new(1.0, 0.0, EaseFunction::BounceOut);
    let alpha = fade.sample_clamped(score.age / FADE_SECONDS);
    for mut banner in &mut banners {
        banner.0.set_alpha(alpha);
    }
}

fn main() {
    App::new()
        .insert_resource(Score {
            red: 0,
            blue: 0,
            age: 0.0,
        })
        .add_systems(Update, update_scoreboard)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    const GOLD: Color = Color::srgb(1.0, 0.8, 0.2);

    fn show(red: u32, blue: u32, age: f32) -> (Color, Color) {
        let mut app = App::new();
        app.insert_resource(Score { red, blue, age })
            .add_systems(Update, update_scoreboard);
        let lamp = app.world_mut().spawn(Lamp(Color::BLACK)).id();
        let banner = app.world_mut().spawn(Banner(GOLD)).id();
        app.update();
        (
            app.world().get::<Lamp>(lamp).unwrap().0,
            app.world().get::<Banner>(banner).unwrap().0,
        )
    }

    fn assert_lamp(red: u32, blue: u32, share: f32) {
        let got = Oklaba::from(show(red, blue, 0.0).0);
        let (a, b) = (Oklaba::from(RED), Oklaba::from(BLUE));
        let lerp = |x: f32, y: f32| x + (y - x) * share;
        assert!(
            close(got.lightness, lerp(a.lightness, b.lightness))
                && close(got.a, lerp(a.a, b.a))
                && close(got.b, lerp(a.b, b.b))
                && close(got.alpha, 1.0),
            "score {red}-{blue}: the lamp should be {share} of the way from RED to BLUE \
             in Oklab, got {got:?}"
        );
    }

    #[test]
    fn the_lamp_leans_towards_the_leader() {
        assert_lamp(3, 1, 0.25);
        assert_lamp(1, 4, 0.8);
        assert_lamp(5, 0, 0.0);
        assert_lamp(0, 2, 1.0);
    }

    #[test]
    fn a_goalless_night_is_an_even_mix() {
        assert_lamp(0, 0, 0.5);
    }

    #[test]
    fn the_banner_fades_out() {
        for (age, expected) in [(0.0, 1.0), (0.5, 0.52734), (1.0, 0.28125), (2.0, 0.0), (60.0, 0.0)] {
            let banner = show(1, 0, age).1;
            let alpha = banner.alpha();
            assert!(close(alpha, expected), "{age}s after a point: alpha {alpha}, not {expected}");
            assert_eq!(banner.with_alpha(1.0), GOLD, "only the alpha should change");
        }
    }
}
