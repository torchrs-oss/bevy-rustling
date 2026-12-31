# The bevy-rustling guide

bevy-rustling is a course of small broken programs. You repair them one at a time, and each repair teaches one idea of the Bevy game engine.

- **New here?** Read [Start here](0-course/01-start-here.md). It takes you from an empty folder to your first solved exercise.
- **Working through the course?** Each chapter has a page with the lesson of every exercise, the task, the command that checks it, and a hint that stays folded until you open it. The same lesson is at the top of each exercise file, so you can work without these pages.
- **You need Rust, and no Bevy.** Structs, traits, closures and borrowing are assumed. Everything about Bevy is explained when it first appears.
- **You need no window and no graphics card.** Every exercise runs in a terminal, and its tests say whether you solved it.

The chapters build on each other, so take them in order. No page shows a solution.

<!-- chapters -->
### [Using the course](0-course/README.md)

Install the course, learn how an exercise file is laid out, and find out what to do when a test will not pass.

| | Page | What it covers |
| --- | --- | --- |
| 01 | [Start here](0-course/01-start-here.md) | Install Rust, download the course, solve the first exercise, and learn what the watch mode shows you. |
| 02 | [How an exercise is built](0-course/02-how-an-exercise-is-built.md) | Know the four parts of an exercise file, which of them you may change, and what it means to pass. |
| 03 | [When you are stuck](0-course/03-when-you-are-stuck.md) | Work out what an error is telling you, look up the part of Bevy it is about, and avoid the usual surprises of testing without a window. |
| 04 | [Beyond the terminal](0-course/04-beyond-the-terminal.md) | See which parts of Bevy the course leaves out because they need a window, a graphics card or a speaker, and which official example shows each one. |

### [Foundations](1-foundations/README.md)

Learn the parts every Bevy program is made of: entities, components, systems, queries, resources, commands, schedules and plugins.

| | Chapter | What you will do |
| --- | --- | --- |
| 00 | [Hello, ECS](1-foundations/00-intro.md) | Start an app, choose which systems it runs, and spawn an entity with components. |
| 01 | [Entities and Components](1-foundations/01-components.md) | Define components, spawn entities with them, read and change them, and see what happens to an ID after a despawn. |
| 02 | [Systems and the App](1-foundations/02-systems.md) | Write functions that Bevy can run, add them to a schedule, and step an app one frame at a time. |
| 03 | [Queries](1-foundations/03-queries.md) | Find the entities a system works on with data, filters, lookups by ID and pairwise comparisons. |
| 04 | [Resources and Locals](1-foundations/04-resources.md) | Keep data that belongs to no entity of yours in resources, and give a system private memory with `Local`. |
| 05 | [Commands](1-foundations/05-commands.md) | Order entities to be created, changed and despawned, and know when those orders are carried out. |
| 06 | [Ordering and System Sets](1-foundations/06-scheduling.md) | Say which system goes first with `before`, `after`, `chain` and system sets. |
| 07 | [Plugins and App Structure](1-foundations/07-plugins.md) | Pack parts of an app into plugins, give them settings, and collect them in plugin groups. |
| 08 | [Query Conflicts and Borrowing](1-foundations/08-conflicts.md) | Read Bevy's access conflict errors and resolve them with `Without`, `ParamSet` and `get_many_mut`. |
| 09 | [Puzzle: Game of Life](1-foundations/09-puzzle-life.md) | Build Conway's Game of Life in four stages from everything in Part I. |

### [Control flow and communication](2-control-flow/README.md)

Decide when systems run, let them tell each other what happened, and link entities to one another.

| | Chapter | What you will do |
| --- | --- | --- |
| 10 | [Run Conditions](2-control-flow/10-run-conditions.md) | Decide whether a system runs at all, with conditions of your own and the ones Bevy provides. |
| 11 | [States](2-control-flow/11-states.md) | Move an app between screens with states, and tie systems and entities to the state they belong to. |
| 12 | [Time and Timers](2-control-flow/12-time.md) | Move things at the same speed on every computer, and use timers, pauses and the fixed timestep. |
| 13 | [Messages](2-control-flow/13-messages.md) | Let systems talk through messages, and know when a message arrives late or is lost. |
| 14 | [Events and Observers](2-control-flow/14-observers.md) | Run code at the moment something happens, on one entity or along a chain of them. |
| 15 | [Change Detection](2-control-flow/15-change-detection.md) | React only to what was added, changed or removed since a system last ran. |
| 16 | [Hierarchies and Relationships](2-control-flow/16-relationships.md) | Link entities into trees with `ChildOf`, walk those trees, and define relationships of your own. |
| 17 | [Required Components, Hooks, Immutability](2-control-flow/17-lifecycle.md) | Build rules into components: what they require, what runs when they come and go, and what cannot change. |
| 18 | [Puzzle: Sokoban](2-control-flow/18-puzzle-sokoban.md) | Build the crate-pushing puzzle Sokoban in four stages from everything in Part II. |

### [The engine](3-engine/README.md)

Work with the parts of Bevy that make it a game engine: input, transforms, assets, cameras, user interfaces, animation and scenes.

| | Chapter | What you will do |
| --- | --- | --- |
| 19 | [Input](3-engine/19-input.md) | Read the keyboard and the mouse, and keep the actions of a game apart from its buttons. |
| 20 | [Transforms](3-engine/20-transforms.md) | Place, turn and scale entities, nest them, and convert between local space and world space. |
| 21 | [Math, Shapes, Curves, Color](3-engine/21-math.md) | Use Bevy's vectors, rotations, shapes, ray casts, easing curves and colour spaces. |
| 22 | [Assets](3-engine/22-assets.md) | Store, share and load assets through handles, and teach Bevy a file format of your own. |
| 23 | [Cameras, Meshes, Sprites, Visibility](3-engine/23-scene-parts.md) | Describe cameras, meshes, sprites and lights as data on entities, and control what is visible. |
| 24 | [UI, Widgets, Picking](3-engine/24-ui.md) | Lay out a user interface, style its text, and make it work with a pointer and with the keyboard. |
| 25 | [Animation](3-engine/25-animation.md) | Write animation clips from curves, play and blend them, and fire events from inside a clip. |
| 26 | [Reflection](3-engine/26-reflection.md) | Inspect and change values whose types you do not know, by the names of their fields. |
| 27 | [Scenes: BSN and World Serialization](3-engine/27-scenes.md) | Describe entities with `bsn!`, combine such scenes, and save a world to text and load it again. |
| 28 | [Tasks, Diagnostics, Logging](3-engine/28-tasks.md) | Do slow work on background threads, record diagnostics, and log at the right level. |

### [Advanced ECS](4-advanced/README.md)

Go below the everyday API: write your own system parameters, take the whole world at once, build queries at run time, and control how schedules are executed.

| | Chapter | What you will do |
| --- | --- | --- |
| 29 | [Custom System Params and Query Data](4-advanced/29-system-params.md) | Bundle system parameters and query data into types of your own, and write generic systems. |
| 30 | [One-shot Systems, Callbacks, Errors](4-advanced/30-one-shot.md) | Run a system on demand, store one on an entity as a callback, and decide who handles its errors. |
| 31 | [Exclusive Systems and Direct World Access](4-advanced/31-world-access.md) | Work on the whole `World` at once in exclusive systems, and borrow it in pieces. |
| 32 | [Dynamic Components and Queries](4-advanced/32-dynamic.md) | Handle components and queries that are only known while the program runs. |
| 33 | [Storage, Archetypes, Parallelism](4-advanced/33-performance.md) | See how Bevy stores components, what moving an entity costs, and how to spread work over threads. |
| 34 | [Custom Schedules and Executors](4-advanced/34-schedules.md) | Create schedules of your own, run them when you choose, and pick the executor that runs them. |
| 35 | [Sub-apps and Extraction](4-advanced/35-render-world.md) | Copy data from the main world into a second one each frame, as Bevy's renderer does. |
| 36 | [Final Puzzle: The Dungeon Tick](4-advanced/36-puzzle-dungeon.md) | Build a small roguelike in five stages from everything in the course. |
<!-- /chapters -->
