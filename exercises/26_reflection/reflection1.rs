//! reflection1 -- "The Magnifying Glass"
//!
//! The detective kneels in the flowerbed and holds a glass over a footprint. It is
//! a curious glass: it works on any piece of evidence, and all it needs is the
//! *name* of the thing you want to see. "Length," she mutters, and there it is.
//!
//! Rust normally forgets the names of fields when it compiles your program.
//! `#[derive(Reflect)]` keeps them, so that code can look at a value whose type it
//! does not know. Editors, save games and scene files are all built on this.
//!
//! Every struct with named fields that derives `Reflect` implements the trait
//! `Struct`. Through a `&dyn Struct` you ask for a field by name *and* type:
//!
//! ```ignore
//! let glass: &dyn Struct = &teacup;
//! glass.get_field::<u32>("cracks")   // Some(&3)
//! glass.get_field::<u32>("handle")   // None: no such field
//! glass.get_field::<f32>("cracks")   // None: the field is not an f32
//! ```
//!
//! `measure` below already does this. But a glass that only looks is half a tool:
//! the constable's numbers are often wrong, and somebody has to correct them.
//!
//! Your mission: finish `correct`, which changes a field through the glass.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/reflection.rs

use bevy::prelude::*;

#[derive(Reflect)]
struct Footprint {
    length_cm: f32,
    depth_cm: f32,
    muddy: bool,
}

/// Reads the measurement called `field`, if the evidence has one.
fn measure(evidence: &dyn Struct, field: &str) -> Option<f32> {
    evidence.get_field::<f32>(field).copied()
}

/// Overwrites the measurement called `field` and returns `true`.
/// If the evidence has no `f32` field of that name, it returns `false`.
fn correct(evidence: &mut dyn Struct, field: &str, value: f32) -> bool {
    // TODO: find the field by its name, change it, and report whether that worked.
    // This function has to work for every kind of evidence, not only footprints.
    false
}

fn main() {
    let mut print = Footprint { length_cm: 27.0, depth_cm: 1.5, muddy: true };
    println!("The constable wrote: {:?} cm", measure(&print, "length_cm"));
    let corrected = correct(&mut print, "length_cm", 31.0);
    println!("Corrected: {corrected}. Now: {:?} cm", measure(&print, "length_cm"));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Evidence that `correct` has never heard of.
    #[derive(Reflect)]
    struct CigarAsh {
        grams: f32,
        brand: String,
    }

    #[test]
    fn a_footprint_is_corrected() {
        let mut print = Footprint { length_cm: 27.0, depth_cm: 1.5, muddy: true };
        assert!(
            correct(&mut print, "length_cm", 31.0),
            "`length_cm` is an f32 field of Footprint, so `correct` should return true"
        );
        assert_eq!(print.length_cm, 31.0, "`length_cm` should have been overwritten");
        assert_eq!(print.depth_cm, 1.5, "only the named field should change");
        assert!(correct(&mut print, "depth_cm", 2.0));
        assert_eq!(print.depth_cm, 2.0, "`depth_cm` should have been overwritten");
    }

    #[test]
    fn the_glass_works_on_any_evidence() {
        let mut ash = CigarAsh { grams: 0.4, brand: "Trichinopoly".into() };
        assert!(
            correct(&mut ash, "grams", 0.7),
            "`correct` should work for every reflected struct, whatever its type"
        );
        assert_eq!(measure(&ash, "grams"), Some(0.7));
        assert_eq!(ash.brand, "Trichinopoly");
    }

    #[test]
    fn wrong_names_and_wrong_types_are_refused() {
        let mut print = Footprint { length_cm: 27.0, depth_cm: 1.5, muddy: true };
        assert!(!correct(&mut print, "smell", 9.0), "a footprint has no field `smell`");
        assert!(!correct(&mut print, "muddy", 1.0), "`muddy` is a bool, not an f32");
        assert!(print.muddy, "`muddy` should not have been touched");
    }
}
