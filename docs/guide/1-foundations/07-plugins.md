<!-- Written by tools/gen_guide.py from exercises/07_plugins. Change the exercises, not this file. -->

# Plugins and App Structure

Pack parts of an app into plugins, give them settings, and collect them in plugin groups.

Welcome aboard Station Ferris, a space station assembled module by module.
Bevy apps are assembled the same way, out of plugins. You will write your own
plugins as structs and as functions, give them settings, pack them into plugin
groups, and launch a headless app without any plugin being installed twice.

![Three plugins on the left: a unit struct, a plain function and a struct with settings. Each adds resources and systems to the App on the right, which ends up with all of them.](../../images/guide/07_plugins.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## plugins1: Some Assembly Required

Welcome aboard Station Ferris! A space station is bolted together module by
module, and a Bevy app is built the same way: out of plugins. A plugin is a
bundle of setup (resources, systems, ...) that can be added to any `App`.

One way to make one is to implement the `Plugin` trait. Its `build` method
receives the `App` and configures it with the same calls you would make in
`main`:

```rust
struct RadarPlugin;
impl Plugin for RadarPlugin {
    fn build(&self, app: &mut App) { /* app.init_resource..., app.add_systems... */ }
}
app.add_plugins(RadarPlugin); // calls `build` right away
```

> **Your task.** The life support module has arrived as an empty shell. Wire it
> up, so that the crew gets fresh air every frame.

Open [`exercises/07_plugins/plugins1.rs`](../../../exercises/07_plugins/plugins1.rs), and check it with:

```console
$ bevy-rustling run plugins1
```

<details>
<summary>Hint</summary>

Inside `build`, use `app` just like in `main`: `init_resource` creates the
resource from its default, and `add_systems` puts a system in a schedule.
`Update` is the schedule that runs every frame.

</details>

Further reading: [`examples/app/plugin.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/plugin.rs).

## plugins2: Snap-on Modules

Writing a struct and an `impl` for every module is a lot of paperwork. Any
function that takes `&mut App` is already a plugin:

```rust
fn radar(app: &mut App) { app.add_systems(Update, sweep); }

app.add_plugins(radar); // no parentheses: you hand over the function itself
```

A plugin receives the whole `App`, so it can also add *other* plugins. That
lets you build big things out of small ones: `main` adds the station, and the
station adds its modules. `add_plugins` accepts a tuple to add several.

> **Your task.** The hydroponics bay is still a blueprint. Finish it, then make
> sure `station` installs both the solar array and the hydroponics bay, as
> plugins. (Calling the functions yourself would run the same code, but the
> `App` would not know it has those modules.)

Open [`exercises/07_plugins/plugins2.rs`](../../../exercises/07_plugins/plugins2.rs), and check it with:

```console
$ bevy-rustling run plugins2
```

<details>
<summary>Hint</summary>

`hydroponics` has the same shape as `solar_array`. Inside `station`, call
`app.add_plugins` with the two function names (a tuple works), without calling
them yourself.

</details>

Further reading: [`Plugin` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/app/trait.Plugin.html).

## plugins3: Factory Settings

The station's thrusters ship in several sizes: a big one for the main hull, a
tiny one for the escape pod. A plugin struct can have fields, so whoever adds
it gets to choose the settings:

```rust
app.add_plugins(RadarPlugin { range: 500 });
```

`build` reads them through `&self`. It only *borrows* the plugin, and the app
keeps running long after `build` has returned, so systems cannot hold on to
`self`. Copy what you need out of it: into a resource, or into a `move`
closure used as a system:

```rust
let range = self.range;
app.add_systems(Update, move |mut dish: ResMut<Dish>| dish.reach = range);
```

> **Your task.** This thruster ignores its settings and always runs on the
> factory defaults. Make it respect `tank_size` and `burn_rate`.

Open [`exercises/07_plugins/plugins3.rs`](../../../exercises/07_plugins/plugins3.rs), and check it with:

```console
$ bevy-rustling run plugins3
```

<details>
<summary>Hint</summary>

`tank_size` can go straight into `Fuel`. For `burn_rate`, copy it into a local
variable first and make the system closure `move` that variable in.

</details>

Further reading: [`examples/app/plugin.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/plugin.rs).

## plugins4: The Flat-Pack Station

Ordering a station one module at a time gets old. A `PluginGroup` is a whole
kit: a list of plugins, built in the order you list them.

```rust
struct BridgePlugins;
impl PluginGroup for BridgePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(RadarPlugin).add(RadioPlugin)
    }
}
```

Whoever adds a group can still customise it first: `BridgePlugins.build()`
returns the builder, `.disable::<P>()` leaves plugin `P` out, and `.set(value)`
replaces the group's copy of a plugin with yours. (`MinimalPlugins` is a
group too, which is why you have seen `MinimalPlugins.set(..)`.)

> **Your task.** Pack the kit, then order the special "night shift" variant.
> Order it by adjusting `StationPlugins`, not by packing a second kit.

Open [`exercises/07_plugins/plugins4.rs`](../../../exercises/07_plugins/plugins4.rs), and check it with:

```console
$ bevy-rustling run plugins4
```

<details>
<summary>Hint</summary>

In the group, chain one `.add(..)` per plugin onto the builder. In
`night_shift`, chain `.disable::<..>()` and `.set(..)` onto
`StationPlugins.build()`; `set` takes a whole new `LightsPlugin` value.

</details>

Further reading: [`examples/app/plugin_group.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/plugin_group.rs).

## plugins5: Launch Day

Time to launch! But the last inspection turned up trouble.

* A plugin may only be added to an app **once**; a second time panics. When
  two modules depend on the same third one, each can ask first:
  `if !app.is_plugin_added::<RadarPlugin>() { .. }`
* A plugin that is *meant* to be added several times (say, with different
  settings) can say so by implementing one more method of `Plugin`:
  `fn is_unique(&self) -> bool`.
* `App::new()` knows very little. It has no clock, for instance. A program
  without a window starts from `MinimalPlugins` (task pools, frame counter,
  time, and a runner that keeps calling `update`). By default that runner
  loops forever; `.set(ScheduleRunnerPlugin::run_once())` stops after one.

> **Your task.** Get `station_app` through launch. It must have everything it
> needs, both airlocks, and it must run a single frame and quit.

Open [`exercises/07_plugins/plugins5.rs`](../../../exercises/07_plugins/plugins5.rs), and check it with:

```console
$ bevy-rustling run plugins5
```

<details>
<summary>Hint</summary>

Three separate jobs. Guard each `add_plugins(PowerPlugin)` with
`is_plugin_added`. Add `is_unique` returning `false` to the airlock's
`impl Plugin`. In `station_app`, add `MinimalPlugins`, using `set` to replace
its `ScheduleRunnerPlugin` with a run-once one.

</details>

Further reading: [`examples/app/headless.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/headless.rs).

---

Next: [Query Conflicts and Borrowing](08-conflicts.md)
