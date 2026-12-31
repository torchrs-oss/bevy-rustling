//! messages2 -- "Everybody Keeps Their Own Bookmark"
//!
//! The accountant counts the letters and adds up their stamps. The archivist
//! files the name of every sender. Both need to see *all* the mail.
//!
//! A message is not used up when somebody reads it. Instead, every
//! `MessageReader` parameter of every system keeps a private bookmark (a
//! "cursor"): the position up to which *it* has read.
//!
//! * `read()` gives the messages after the bookmark and moves the bookmark along.
//! * Other readers have their own bookmarks, so they are not affected.
//! * The bookmark survives from frame to frame, so nothing is read twice.
//!
//! The accountant's books are wrong: the letters are counted, but the stamps
//! always add up to zero. And the archivist has not started work at all.
//!
//! Your mission: repair `count_mail` and give `file_mail` its own reader.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/message/struct.MessageReader.html

use bevy::prelude::*;

#[derive(Message)]
struct Letter {
    from: String,
    stamps: u32,
}

#[derive(Resource, Default)]
struct Ledger {
    letters: usize,
    stamps: u32,
}

#[derive(Resource, Default)]
struct Archive(Vec<String>);

// One pass: `read()` moves the bookmark, so a second call would find nothing new.
fn count_mail(mut mail: MessageReader<Letter>, mut ledger: ResMut<Ledger>) {
    for letter in mail.read() {
        ledger.letters += 1;
        ledger.stamps += letter.stamps;
    }
}

fn file_mail(mut mail: MessageReader<Letter>, mut archive: ResMut<Archive>) {
    for letter in mail.read() {
        archive.0.push(letter.from.clone());
    }
}

struct PostOfficePlugin;

impl Plugin for PostOfficePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Letter>()
            .init_resource::<Ledger>()
            .init_resource::<Archive>()
            .add_systems(Update, (count_mail, file_mail).chain());
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(PostOfficePlugin);
    app.world_mut().write_message(Letter { from: "Ada".into(), stamps: 2 });
    app.update();
    let ledger = app.world().resource::<Ledger>();
    println!("{} letter(s), {} stamp(s)", ledger.letters, ledger.stamps);
    println!("Filed: {:?}", app.world().resource::<Archive>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn write(app: &mut App, from: &str, stamps: u32) {
        let from = from.to_string();
        app.world_mut().write_message(Letter { from, stamps });
    }

    #[test]
    fn the_books_and_the_archive_both_see_all_the_mail() {
        let mut app = App::new();
        app.add_plugins(PostOfficePlugin);

        write(&mut app, "Ada", 2);
        write(&mut app, "Grace", 3);
        app.update();
        write(&mut app, "Linus", 4);
        app.update();
        app.update();

        let ledger = app.world().resource::<Ledger>();
        assert_eq!(ledger.letters, 3, "each letter is counted exactly once");
        assert_eq!(ledger.stamps, 9, "the accountant lost track of the stamps");
        assert_eq!(
            app.world().resource::<Archive>().0,
            ["Ada", "Grace", "Linus"],
            "the archivist needs every sender, once"
        );
    }

    #[test]
    fn the_archivist_reads_the_mail_himself() {
        let mut app = App::new();
        app.add_message::<Letter>()
            .init_resource::<Archive>()
            .add_systems(Update, file_mail);
        write(&mut app, "Ada", 2);
        app.update();
        assert_eq!(
            app.world().resource::<Archive>().0,
            ["Ada"],
            "`file_mail` needs a `MessageReader` of its own: it must work without the accountant"
        );
    }
}
