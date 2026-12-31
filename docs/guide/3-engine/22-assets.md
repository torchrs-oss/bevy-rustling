<!-- Written by tools/gen_guide.py from exercises/22_assets. Change the exercises, not this file. -->

# Assets

Store, share and load assets through handles, and teach Bevy a file format of your own.

Welcome to the art gallery. Paintings are big, shared and slow to deliver, which is
exactly what Bevy's assets are for: data that lives in one storeroom, while entities
only hold tickets to it. You will hang paintings, share them, keep the janitor away
from them, wait for couriers, teach Bevy a new file format, and run an opening night.

No image files here: the "files" live in memory. To see real assets on screen, try
<https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/asset_loading.rs>

![Eight frames in the life of a painting. The handle exists from frame 1, the asset arrives in frame 4. Two entities hold strong handles; when the second is dropped in frame 7 the asset is removed a frame later.](../../images/guide/22_assets.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## assets1: A Bare Nail on the Wall

Opening day at the gallery. The frame hangs on its nail, the visitors lean in,
and there is nothing inside it.

Big pieces of shared data (images, meshes, sounds, or our paintings) are
*assets*. They do not live on entities. All assets of one type `T` live in one
resource, `Assets<T>`: the gallery's storeroom. You put a value in, and get back
a `Handle<T>`, a small ticket that says which asset you mean:

```rust
let ticket: Handle<Vase> = vases.add(Vase { .. });   // store it
let vase: Option<&Vase> = vases.get(&ticket);        // look it up again
```

An entity shows an asset by having a component with a handle inside.
Bevy's own `Sprite` and `Mesh3d` work just like our `Frame` does here.

Two things make a type an asset: `#[derive(Asset, TypePath)]`, and
`app.init_asset::<T>()`, which creates the storeroom (`AssetPlugin` comes first).
Both are already done below.

> **Your task.** Store the painting, and hang its handle in the frame.

Open [`exercises/22_assets/assets1.rs`](../../../exercises/22_assets/assets1.rs), and check it with:

```console
$ bevy-rustling run assets1
```

<details>
<summary>Hint</summary>

`paintings` is the storeroom, and the header shows its method for storing a value.
Keep what it returns in a variable: that is what belongs inside `Frame`.

</details>

Further reading: [`Assets` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/asset/struct.Assets.html).

## assets2: The Misspelled Masterpiece

The gallery owns one famous painting, and three posters around town show it.
Then the restorer finds a spelling mistake in the title. She fixes the original,
and every poster in town still has the mistake.

A handle is a ticket, and tickets are cheap to copy. `handle.clone()` does not
copy the asset: both handles lead to the *same* value in `Assets<T>`. A thousand
entities can share one asset, and a change to it is seen by all of them.
Calling `add` again, on the other hand, stores another, separate asset.

To change a stored asset, use `get_mut`. It returns an `Option`, and what is
inside must be bound with `mut`:

```rust
if let Some(mut vase) = vases.get_mut(&handle) {
    vase.cracks = 0;
}
```

> **Your task.** Let the posters share the original, and write the restorer's system.

Open [`exercises/22_assets/assets2.rs`](../../../exercises/22_assets/assets2.rs), and check it with:

```console
$ bevy-rustling run assets2
```

<details>
<summary>Hint</summary>

In the loop, `original` is a handle, and handles can be cloned. In `fix_title`, the
frame's handle is `original.0`. Pass a reference to it to `paintings.get_mut`, and do
not forget the `mut` in `Some(mut ..)`.

</details>

Further reading: [`examples/asset/alter_mesh.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/alter_mesh.rs).

## assets3: The Overzealous Janitor

Every night a janitor clears the storeroom. His rule: a painting nobody holds a
ticket for is rubbish. And yet The Storm, whose frame came down a week ago, is still
in the storeroom. Somebody is holding on to it.

The handle you get from `Assets::add` is a *strong* handle. Bevy counts these:
while at least one exists, the asset stays. When the last one is dropped (its
entity is despawned, say), the asset is removed in the next frame.

Sometimes you want to point at an asset without keeping it alive. That is an
`AssetId<T>`: get one with `handle.id()`. It is `Copy`, it is not counted, and
looking it up gives `None` once the asset is gone.

|              | keeps the asset | looking it up            |
|--------------|-----------------|--------------------------|
| `Handle<T>`  | yes             | `paintings.get(&handle)` |
| `AssetId<T>` | no              | `paintings.get(id)`      |

The gallery's rules:
1. A painting stays as long as a frame shows it.
2. When its frame is taken down, the painting leaves the storeroom, unless
   somebody else still has a handle to it.
3. The catalogue lists every painting, but never keeps one in the building.

> **Your task.** Somebody mixed up who holds the handles. Put it right.

Open [`exercises/22_assets/assets3.rs`](../../../exercises/22_assets/assets3.rs), and check it with:

```console
$ bevy-rustling run assets3
```

<details>
<summary>Hint</summary>

Swap the two types: frames own (`Handle`), the catalogue only refers (`AssetId`).
In `hang_paintings`, take the `.id()` before the handle moves into the frame. In
`still_here`, `get` wants an `AssetId`, not a reference to one; it is `Copy`.

</details>

Further reading: [`Handle` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/asset/enum.Handle.html).

## assets4: The Courier Is Still on the Road

Two paintings are ordered from the depot across town. The gallery director pulls
the curtains aside at once, and the visitors applaud politely: a blank wall.

Most assets come from files. The `AssetServer` resource loads them:

```rust
let handle: Handle<Vase> = asset_server.load("ming.vase");
```

`load` returns *immediately*. You get a valid handle, but the file is read by a
background task, and the asset turns up in `Assets<T>` some frames later. Until
then `get` returns `None`. Nobody can say how many frames it will take, so do
not wait for a number of frames, and never block: look again in every frame.

* `paintings.get(&handle)` is `Some(..)` once the asset is there.
* `asset_server.is_loaded(&handle)` answers the same question without the asset.

The rules:
1. A curtain stays closed while its painting is still on the road.
2. When a painting has arrived, its curtain is replaced by `Unveiled(title)`.
   Paintings do not wait for each other.

> **Your task.** Fix `unveil`, and the schedule it runs in.
>
> There are no real files in this course. The `Depot` from the course's `support` crate
> keeps them in memory. Its `TextLoader` turns the text of a file into a `Painting`; in
> the next exercise you will write such a loader yourself. The tests can `hold` a file
> back, so that it does not arrive until they `release` it.

Open [`exercises/22_assets/assets4.rs`](../../../exercises/22_assets/assets4.rs), and check it with:

```console
$ bevy-rustling run assets4
```

<details>
<summary>Hint</summary>

Two changes. `unveil` should skip a frame whose painting is still `None` (`continue`
leaves the curtain as it is). And it needs more than one chance to look, so move it
to a schedule that runs in every frame.

</details>

Further reading: [`examples/asset/asset_loading.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/asset_loading.rs).

## assets5: The Archivist's Handwriting

The depot sends paintings as text files in the old archivist's own format:

```text
title: The Storm
artist: R. Vane
year: 1887
```

Bevy has never seen a `.painting` file. You have to teach it, with a type that
implements `AssetLoader`: bytes go in, an asset comes out. Its parts:

* `type Asset`: what the loader produces.
* `type Settings`: options for a load. We have none, so `()`.
* `type Error`: what can go wrong. With `BevyError`, `?` works on any error.
* `load`: an `async fn`. It runs in a background task and has no access to the
  world. `reader.read_to_end(&mut bytes).await?` reads the file into a `Vec<u8>`.
* `extensions`: file endings (without the dot) that belong to this loader. Bevy
  needs them when nobody says which type a file has, as in `load_folder`.

Finally, the app has to know the loader: `app.init_asset_loader::<L>()`.

If `load` returns an error, the game goes on. The asset just never appears, its
load state becomes `Failed`, and the error is logged. So return errors, don't panic!

> **Your task.** Finish the loader and register it.
> (The files are in a `Depot` in memory, as before.)

Open [`exercises/22_assets/assets5.rs`](../../../exercises/22_assets/assets5.rs), and check it with:

```console
$ bevy-rustling run assets5
```

<details>
<summary>Hint</summary>

Start with an empty `Vec<u8>` and the `read_to_end` call from the header.
`String::from_utf8` returns a `Result`, so `?` does the rest, and `parse_painting`
already returns the right type. The extension is written without a dot. The method to
register the loader can be chained after `init_asset`.

</details>

Further reading: [`examples/asset/custom_asset.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/custom_asset.rs).

## assets6: The Plaque Painter

Below every frame is a brass plaque with the painting's title. The plaque painter
is diligent: he repaints every plaque in every single frame of the game. The
gallery is running out of paint.

He only has to work when a painting changes. `Changed<Frame>` does not help: the
handle in the frame stays the same, while the asset behind it changes. But
`Assets<T>` reports what happens to it, with messages of type `AssetEvent<T>`:

| message                         | sent when the asset ...                    |
|---------------------------------|--------------------------------------------|
| `Added { id }`                  | was put into `Assets<T>`                   |
| `Modified { id }`               | was changed through `get_mut`, or replaced |
| `Removed { id }`                | was taken out of `Assets<T>`               |
| `Unused { id }`                 | lost its last strong handle                |
| `LoadedWithDependencies { id }` | was loaded, and all it needs is there too  |

You read them with a normal `MessageReader<AssetEvent<Painting>>`. The `id` is an
`AssetId`; compare it with `frame.0.id()`. The messages are sent in `PostUpdate`,
so a system in `Update` sees them one frame later.

The painter's rules:
1. When a painting is added or modified, its plaques are repainted with its title,
   even if that is still the same.
2. When a painting is removed, its plaques say "On loan".
3. Each repainted plaque costs one pot of paint. No message about its painting
   means no paint, even if a visitor has scribbled on the plaque.

> **Your task.** Make the painter listen to `AssetEvent`s.

Open [`exercises/22_assets/assets6.rs`](../../../exercises/22_assets/assets6.rs), and check it with:

```console
$ bevy-rustling run assets6
```

<details>
<summary>Hint</summary>

Add a `MessageReader<AssetEvent<Painting>>` parameter and make `events.read()` the
outer loop. Get the `id` out of the three variants from the rules and skip the other
two. The loop you already have goes inside, and skips every frame whose handle has a
different id.

</details>

Further reading: [`AssetEvent` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/asset/enum.AssetEvent.html).

## assets7: Opening Night

The big night: a whole exhibition arrives from the depot. A `.show` file has its
title in the first line, and the path of one painting in every other line:

```text
Weather in Oil
storm.painting
calm.painting
```

An `Exhibition` is an asset that needs other assets: its *dependencies*.

* In a loader, `load_context.load(path)` works like `asset_server.load`. It returns
  a handle at once and records that asset as a dependency of this one.
* An asset that was built in code has no loader to record anything. There, Bevy
  looks at the handles in the fields marked with `#[dependency]`. Always mark them.

"Is it loaded?" now has more than one answer. For the exhibition's handle:

* `asset_server.is_loaded(..)`: the `.show` file is here. The paintings? Who knows.
* `asset_server.is_loaded_with_dependencies(..)`: everything is here.
* `asset_server.recursive_dependency_load_state(..).is_failed()`: the exhibition
  itself, or anything it needs, could not be loaded.

The rules of the night:
1. The loader reads the title and starts loading the paintings, in the order of
   the file. A file without a first line is an error.
2. The doors stay `Closed` until the exhibition and all its paintings are here.
   Then they are `Open` with the titles of the paintings, in order.
3. If any part of the exhibition fails to load, the night is `Cancelled`.
4. All of this also holds for a private show that was put together in code.

> **Your task.** Complete the asset, the loader and the doors.
> (`Depot` and `TextLoader` are the same helpers as in assets4.)

Open [`exercises/22_assets/assets7.rs`](../../../exercises/22_assets/assets7.rs), and check it with:

```console
$ bevy-rustling run assets7
```

<details>
<summary>Hint</summary>

Asset: one attribute above `paintings`. Loader: `text.lines()` is an iterator, so
`next()` gives the title (`ok_or("..")?` turns `None` into an error), and the rest can
be mapped with `load_context.load` and collected. Doors: check for failure first, then
return early unless everything is loaded, then look up the exhibition and each painting.

</details>

Further reading: [`examples/asset/multi_asset_sync.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/multi_asset_sync.rs).

---

Next: [Cameras, Meshes, Sprites, Visibility](23-scene-parts.md)
