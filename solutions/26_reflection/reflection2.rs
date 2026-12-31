//! reflection2 -- "Follow the Thread"
//!
//! The case file is a mess: rooms inside the file, items inside the rooms, labels
//! inside the items. The detective pins one end of a red thread to the cover and
//! follows it inwards. "Second room. First item. Its weight."
//!
//! Such a thread is a *reflection path*: a string that leads from a reflected value
//! to something deep inside it. It looks like the Rust you would write:
//!
//! ```ignore
//! .owner          a field of a struct
//! .0              a field of a tuple struct, by position
//! [2]             an element of a list or an array
//! house.path::<String>("floors[2].owner.name")   // Result<&String, _>
//! house.path_mut::<String>("floors[2].owner.name")  // Result<&mut String, _>
//! ```
//!
//! For an enum, you write the field straight after the enum: the thread only holds
//! if the value is a variant that has this field. A wrong path, or the wrong type at
//! the end of it, is an `Err` and never a panic. The methods come from the trait
//! `GetPath`, which every reflected type has.
//!
//! Your mission: write down three threads, and finish `amend`, which follows one.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/reflect/trait.GetPath.html

use bevy::prelude::*;

#[derive(Reflect)]
struct CaseFile {
    title: String,
    rooms: Vec<Room>,
    motive: Motive,
}

#[derive(Reflect)]
struct Room {
    name: String,
    items: Vec<Item>,
}

/// What it is, and its weight in grams.
#[derive(Reflect)]
struct Item(String, u32);

#[derive(Reflect)]
enum Motive {
    Unknown,
    Debt { pounds: u32, owed_to: String },
}

/// The name (a `String`) of the second room.
const SECOND_ROOM: &str = "rooms[1].name";
/// The weight (a `u32`) of the first item in the second room.
const WEIGHT_OF_FIRST_ITEM: &str = "rooms[1].items[0].1";
/// The person (a `String`) to whom the money is owed.
const CREDITOR: &str = "motive.owed_to";

/// Replaces the text at the end of `path`. If the path leads nowhere, or to
/// something that is not a `String`, it returns the error message instead.
fn amend(document: &mut dyn Reflect, path: &str, text: &str) -> Result<(), String> {
    let old = document.path_mut::<String>(path).map_err(|error| error.to_string())?;
    *old = text.to_string();
    Ok(())
}

fn blackwood_case() -> CaseFile {
    CaseFile {
        title: "The Blackwood Affair".into(),
        rooms: vec![
            Room { name: "Hall".into(), items: vec![Item("umbrella".into(), 600)] },
            Room {
                name: "Library".into(),
                items: vec![Item("candlestick".into(), 1450), Item("glove".into(), 40)],
            },
        ],
        motive: Motive::Debt { pounds: 900, owed_to: "Colonel Ash".into() },
    }
}

fn main() {
    let mut case = blackwood_case();
    println!("Second room: {:?}", case.path::<String>(SECOND_ROOM));
    println!("Weight:      {:?}", case.path::<u32>(WEIGHT_OF_FIRST_ITEM));
    println!("Creditor:    {:?}", case.path::<String>(CREDITOR));
    println!("Amended:     {:?}", amend(&mut case, "rooms[0].items[0].0", "sword cane"));
    println!("The item:    {}", case.rooms[0].items[0].0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// A document that `amend` has never heard of.
    #[derive(Reflect)]
    struct Diary {
        pages: Vec<Page>,
    }

    #[derive(Reflect)]
    struct Page(String);

    #[test]
    fn the_three_threads_lead_to_the_right_places() {
        let mut case = blackwood_case();
        case.rooms[1].name = "Study".into();
        assert_eq!(
            case.path::<String>(SECOND_ROOM).ok(),
            Some(&"Study".to_string()),
            "SECOND_ROOM should lead to the name of the second room"
        );
        assert_eq!(
            case.path::<u32>(WEIGHT_OF_FIRST_ITEM).ok(),
            Some(&1450),
            "WEIGHT_OF_FIRST_ITEM should lead to the weight of the candlestick"
        );
        assert_eq!(
            case.path::<String>(CREDITOR).ok(),
            Some(&"Colonel Ash".to_string()),
            "CREDITOR should lead to the name inside the motive"
        );
        case.motive = Motive::Unknown;
        assert!(case.path::<String>(CREDITOR).is_err(), "an unknown motive has no creditor");
    }

    #[test]
    fn amend_changes_the_text_at_the_end_of_the_path() {
        let mut case = blackwood_case();
        assert_eq!(amend(&mut case, "rooms[1].items[1].0", "bloody glove"), Ok(()));
        assert_eq!(
            case.rooms[1].items[1].0, "bloody glove",
            "`amend` should replace the String that the path leads to"
        );
        assert_eq!(case.rooms[1].items[1].1, 40, "the weight should not change");
        assert_eq!(case.rooms[1].items[0].0, "candlestick", "other items should not change");

        let mut diary = Diary { pages: vec![Page("Dear diary".into())] };
        assert_eq!(amend(&mut diary, "pages[0].0", "Torn out"), Ok(()));
        assert_eq!(diary.pages[0].0, "Torn out", "`amend` should work on any reflected value");
    }

    #[test]
    fn a_broken_thread_is_an_error_and_not_a_panic() {
        let mut case = blackwood_case();
        for (path, why) in [
            ("rooms[7].name", "there is no eighth room"),
            ("butler", "a case file has no field `butler`"),
            ("motive.pounds", "`pounds` is a number, not a String"),
        ] {
            assert!(amend(&mut case, path, "?").is_err(), "`{path}` should be an Err: {why}");
        }
    }
}
