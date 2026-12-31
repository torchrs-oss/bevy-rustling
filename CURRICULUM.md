# Curriculum

The course map for Bevy 0.20. One directory per chapter under `exercises/`, solved in order.
Read `AUTHORING.md` for the mechanics (file layout, `chapter.toml`, the `dev check` gate).
This file says **what** each chapter teaches and the quality bar for its puzzles.

## Puzzle design rules (the quality bar)

1. **One new idea per exercise.** The learner should be able to say in one sentence what
   they learned. Earlier ideas may be reused freely; later ideas may not be required.
2. **It is a puzzle, not a typo hunt.** The failing state must come from a real Bevy
   concept (a deferred command, a missing filter, a wrong schedule), never from a missing
   semicolon. Prefer "the world behaves wrongly and the test tells you how" over "fill in
   the blank". Vary the shape: fix a bug, complete a system, reorder a schedule, choose the
   right filter, write a system from a spec, predict-then-fix.
3. **Each chapter has a small story world** (given below) used consistently across its
   exercises, so the tests read like puzzle rules: "no sheep may be left outside the pen".
4. **The header teaches.** Every file starts with a doc comment: the story beat (2-4
   lines), the concept explained plainly (5-15 lines, with a tiny code sketch when it
   helps), and a `Further reading` line linking the matching official example
   (`https://github.com/bevyengine/bevy/blob/v0.20.1/examples/...`) or docs.rs page
   (`https://docs.rs/bevy/0.20.1/bevy/...`). Never assume knowledge of older Bevy versions
   and never mention what an API "used to be called".
5. **TODOs say what, hints say how.** `// TODO:` comments state the goal without giving the
   code. The `hint` in `chapter.toml` goes one step further (names the API), and still does
   not paste the answer.
6. **Tests are fair and deterministic.** Tests assert observable world state, with messages
   that explain the rule broken (`assert_eq!(.., "the bees should have ...")`). No wall-clock
   time, no randomness without a seed, no dependence on unordered iteration.
   A test must not be satisfiable by deleting the interesting code.
7. **Difficulty ramps inside the chapter**: first exercise is nearly a demo (one small gap),
   the last is a mini-capstone combining the chapter (15-40 lines for the learner to write).
8. **Size**: exercise files 60-160 lines including header and tests. Learner edits should be
   1-15 lines for normal exercises.
9. **0.20 only, verified.** Every API used must compile against Bevy 0.20.1. The Bevy
   v0.20.1 source and its `examples/` are the truth;
   memory of older Bevy is not.
10. **Exercise names** are `<chapter-stem><n>` (e.g. `queries3`), globally unique, in order.

## Part I: Foundations

| Dir | Title | Story world | Exercises |
|---|---|---|---|
| `00_intro` | Hello, ECS | (done) | 2 |
| `01_components` | Entities and Components | a beehive | 6 |
| `02_systems` | Systems and the App | a clockwork automaton | 6 |
| `03_queries` | Queries | a sheepdog trial | 8 |
| `04_resources` | Resources and Locals | a bank vault | 6 |
| `05_commands` | Commands | a wizard's summoning circle | 7 |
| `06_scheduling` | Ordering and System Sets | a kitchen brigade | 7 |
| `07_plugins` | Plugins and App Structure | a modular space station | 5 |
| `08_conflicts` | Query Conflicts and Borrowing | a fencing duel | 6 |
| `09_puzzle_life` | Puzzle: Game of Life | Conway's Life | 4 |

- **01_components** (`components1..6`): `#[derive(Component)]`, struct/tuple/marker/enum components; spawning with tuples of components; `Name`; reading back via `World` (`world.spawn`, `entity.get::<T>()`); inserting/removing on an existing entity; `Bundle` derive; an entity is just an ID (generations, despawn then lookup fails).
- **02_systems** (`systems1..6`): a system is a function; `App::add_systems`, `Startup` vs `Update`; `app.update()` runs one frame; systems with several params; systems as closures capturing config; the "this function is not a system" compile error and how to read it; multiple systems on one schedule.
- **03_queries** (`queries1..8`): `Query<&T>`, `Query<&mut T>`, tuples, `Entity` in queries; `With`/`Without`; `Option<&T>` and `Has<T>`; `Or<(..)>`; `query.get(entity)`; `Single` and `single()` returning `Result`; `iter_many` (yields `Result` in 0.20); `iter_combinations` for pairwise checks. Last: herd all sheep into the pen using everything.
- **04_resources** (`resources1..6`): `Resource` derive, `insert_resource`/`init_resource`, `Res`/`ResMut`; `Default` vs `FromWorld`; `Option<Res<T>>` for a missing resource; `Local<T>` and why two registrations of the same system have two locals; resources are stored on entities in 0.20 (a bare `Query<Entity>` counts them): teach by a head-count puzzle that is off by one until filtered.
- **05_commands** (`commands1..7`): `Commands` spawn; commands are deferred (pitfall: spawn not visible in the same system); `EntityCommands` insert/remove/despawn; despawning from a query loop; commands on a despawned entity and `try_*`/error handling variants; custom `Command` and `commands.queue(closure)`; delayed commands (`commands.delayed()`).
- **06_scheduling** (`scheduling1..7`): unordered systems have no guaranteed order; `.before/.after`; `.chain()`; sync points (a chained reader sees spawned entities); `SystemSet` derive, `in_set`, `configure_sets`; the built-in schedules `First/PreUpdate/Update/PostUpdate/Last` and `PreStartup/Startup/PostStartup`; `chain_weak`; last: plan a multi-course dinner with sets.
- **07_plugins** (`plugins1..5`): `Plugin` trait; function plugins; plugin with configuration fields; `PluginGroup`; `MinimalPlugins` and what a headless app needs; plugin uniqueness and `is_plugin_added`.
- **08_conflicts** (`conflicts1..6`): error B0001 from two `&mut` queries and fixing with `Without`; `ParamSet`; B0002 `Res` + `ResMut`; `get_many_mut` for two fighters at once; `Query<EntityMut>` clashing with a resource and `Without<IsResource>`; `Single`/`Populated` silently skipping a system. Tests should catch panics at schedule build where relevant (the exercise must fail by test, not by hanging).
- **09_puzzle_life** (`life1..4`): build Conway's Game of Life step by step using only Part I: cells as entities with a `Cell { x, y }` and `Alive` marker; neighbour counting with a resource grid index; applying births/deaths through commands in the right order; final: blinker and glider tests across several `app.update()` calls.

## Part II: Control Flow and Communication

| Dir | Title | Story world | Exercises |
|---|---|---|---|
| `10_run_conditions` | Run Conditions | a lighthouse | 5 |
| `11_states` | States | an arcade cabinet | 7 |
| `12_time` | Time and Timers | a railway timetable | 7 |
| `13_messages` | Messages | a post office | 6 |
| `14_observers` | Events and Observers | a trapped dungeon corridor | 8 |
| `15_change_detection` | Change Detection | a museum night guard | 7 |
| `16_relationships` | Hierarchies and Relationships | a feudal kingdom | 8 |
| `17_lifecycle` | Required Components, Hooks, Immutability | a library catalogue | 7 |
| `18_puzzle_sokoban` | Puzzle: Sokoban | a warehouse keeper | 4 |

- **10_run_conditions**: `run_if` with a closure/system condition; built-in conditions (`resource_exists`, `resource_changed`, `any_with_component`, `on_timer` only if deterministic); combinators (`and_then`/`or_else`/`not` as named in 0.20); a condition on a set; conditions are evaluated even when stacked (0.20 semantics).
- **11_states**: `States` derive, `init_state`, `State<S>`/`NextState<S>`; transitions apply in `StateTransition`, not immediately; `OnEnter`/`OnExit`/`OnTransition`; `in_state`; `DespawnOnExit` state-scoped entities; `SubStates`; `ComputedStates`; `set` vs `set_if_different` re-entering a state.
- **12_time**: `Time::delta_secs` and frame-rate independent motion; driving time deterministically with `TimeUpdateStrategy`; `Timer` (once/repeating, `is_finished`, `just_finished`, multiple wraps); `Stopwatch`; `Time<Virtual>` pause and speed; `FixedUpdate` running 0..n times per frame; reading input-like one-shot flags in fixed time (pitfall 32).
- **13_messages**: `Message` derive, `add_message`, `MessageWriter`/`MessageReader`; each reader has its own cursor; messages live two updates and a gated reader misses them; writer/reader order and the one-frame delay; `MessageMutator` or draining `Messages<T>` directly; last: route parcels through three sorting systems.
- **14_observers**: `Event` + `commands.trigger` + `add_observer` with `On<E>`; observers run immediately when the command applies (contrast with messages); `EntityEvent` and `entity.observe`; lifecycle events `Add`/`Insert`/`Discard`/`Remove`/`Despawn` (exact 0.20 names from the notes); reading the removed value in a `Remove` observer; propagation up `ChildOf` with `propagate`, and stopping it; observers triggering further events (chain reaction puzzle).
- **15_change_detection**: `Changed<T>`; `Added<T>` (and added implies changed); `Ref<T>` with `is_changed`/`is_added`; `DerefMut` flags a change even if the value is equal, `set_if_neq`; detector ordered before the mutator sees it a frame late; `RemovedComponents<T>`; `resource_changed`/`Res::is_changed`.
- **16_relationships**: `ChildOf`/`Children`, `with_children`/`children![]`; you edit `ChildOf`, `Children` follows; despawning a parent despawns descendants; `iter_ancestors`/`iter_descendants`/`root_ancestor`; defining a custom relationship pair (`#[relationship]`/`#[relationship_target]`); `related!` spawning; `linked_spawn` cleanup; last: compute each vassal's liege chain and tax flow.
- **17_lifecycle**: `#[require(..)]` required components and overriding defaults; component hooks (`on_add`/`on_insert`/`on_discard`/`on_remove`, 0.20 names); immutable components and replacing by re-insert; an always-correct index resource maintained by hooks on an immutable component; `Disabled` entities and querying them; storage type `SparseSet` attribute (what it means; behaviour is identical).
- **18_puzzle_sokoban**: a tiny headless Sokoban: level parsed from a string into entities; move intent as a message; push rules via queries; win detection with a state and an observer on a `Solved` event; the final test plays a full solution.

## Part III: The Engine

| Dir | Title | Story world | Exercises |
|---|---|---|---|
| `19_input` | Input | a player piano | 5 |
| `20_transforms` | Transforms | an orrery (model solar system) | 6 |
| `21_math` | Math, Shapes, Curves, Color | a billiards table | 7 |
| `22_assets` | Assets | an art gallery | 7 |
| `23_scene_parts` | Cameras, Meshes, Sprites, Visibility | a theatre stage | 6 |
| `24_ui` | UI, Widgets, Picking | an elevator control panel | 7 |
| `25_animation` | Animation | a puppet theatre | 5 |
| `26_reflection` | Reflection | a detective's magnifying glass | 7 |
| `27_scenes` | Scenes: BSN and World Serialization | an architect's blueprints | 6 |
| `28_tasks` | Tasks, Diagnostics, Logging | a bakery's order tickets | 5 |

- **19_input**: `ButtonInput<KeyCode>` `pressed`/`just_pressed`/`just_released`; simulating keys headless by writing `KeyboardInput` messages; mouse buttons and motion; input run conditions (`input_just_pressed`); mapping raw input to an `Action` message (input abstraction pattern).
- **20_transforms**: `Transform` translate/rotate/scale and `forward()`; `looking_at`; `GlobalTransform` is computed in `PostUpdate` (stale in `Update`); parent-child propagation (moon around planet around sun); `TransformHelper` for an up-to-date value; local vs world space conversion.
- **21_math**: `Vec2/Vec3` ops and `Dir2/Dir3`; `Quat`/`Rot2`; shape primitives and measurement (`bevy::shape` in 0.20); bounding volumes and intersection tests; ray casts; curves and easing (`bevy::curve`); `Color` spaces, mixing, alpha.
- **22_assets**: `Asset` derive and `Assets<T>::add` returning a `Handle`; components hold handles, not data; strong handles keep assets alive (drop the last one); loading is asynchronous (poll `app.update()`); a custom `AssetLoader` reading from an in-memory source; `AssetEvent` messages; assets with dependencies / load state.
- **23_scene_parts**: `Camera2d`/`Camera3d` and `Projection`; `Visibility` inheritance; building a `Mesh` by hand (positions/indices) and from a primitive; `Sprite` fields and anchors; lights as components; `RenderLayers`. Only what is verifiable headless: assert on components, mesh attributes, computed visibility.
- **24_ui**: `Node` flexbox layout verified through `ComputedNode` (if the headless layout recipe works; otherwise assert on the tree built); `Val` units; text (`Text`, `TextSpan`, `TextFont`); `ui_widgets::Button` + `Activate`; a slider/checkbox value-change; `InputFocus` and tab order; picking: `On<PointerClick>` observers on entities, with bubbling.
- **25_animation**: `AnimationClip` with a curve on `Transform::translation`; `AnimationGraph` + `AnimationPlayer`; advancing time by hand and asserting the pose; blending/transition or repeat modes; animation events.
- **26_reflection**: `#[derive(Reflect)]` and field access by name; `GetPath`; the type registry and `#[reflect(Component)]`; inserting a component into an entity knowing only its type name (`ReflectComponent`); dynamic types and `apply`; serialising a reflected value to RON and back; a generic "inspector" that lists every reflected component on an entity.
- **27_scenes**: `bsn!` basics (components, fields, children); scene functions with parameters; composing/inheriting scenes; spawning a scene and waiting until it resolves; capturing entities into a `DynamicWorld` and serialising; loading it back (save-game puzzle) with entity mapping.
- **28_tasks**: spawning work on `AsyncComputeTaskPool` and polling a `Task` component; collecting results without blocking a frame; registering and reading a custom `Diagnostic`; a channel bridge from a background thread into messages; logging levels (compile/run mode exercise).

## Part IV: Advanced ECS

| Dir | Title | Story world | Exercises |
|---|---|---|---|
| `29_system_params` | Custom System Params and Query Data | a Swiss-army toolbelt | 7 |
| `30_one_shot` | One-shot Systems, Callbacks, Errors | a vending machine | 6 |
| `31_world_access` | Exclusive Systems and Direct World Access | a stage manager behind the curtain | 7 |
| `32_dynamic` | Dynamic Components and Queries | a shapeshifter's lab | 5 |
| `33_performance` | Storage, Archetypes, Parallelism | an ant colony | 6 |
| `34_schedules` | Custom Schedules and Executors | a turn-based board game | 6 |
| `35_render_world` | Sub-apps and Extraction | a shadow-puppet screen | 5 |
| `36_puzzle_dungeon` | Final Puzzle: The Dungeon Tick | a roguelike | 5 |

- **29_system_params**: `#[derive(SystemParam)]` bundling queries and resources; `#[derive(QueryData)]` (read-only and mutable) and `#[derive(QueryFilter)]`; generic systems registered for several types; `In<T>` and `.pipe()`/`.map()`; fallible params and what happens when they fail; `ParamSet` inside a derived param or `Local` state; a hand-written `unsafe impl SystemParam` is out of scope, but explain it exists.
- **30_one_shot**: `register_system` + `run_system` with `SystemId`; `run_system_cached`; systems with input/output; storing a `SystemId` in a component as a callback (button on a vending machine); systems returning `Result` and `?`; a custom/global error handler and error severity.
- **31_world_access**: `&mut World` systems; `world.resource_scope`; `SystemState` to use params inside exclusive code (and applying its deferred buffers); `run_system_once`; `DeferredWorld` in hooks/observers; `EntityWorldMut` vs `EntityCommands`; `QueryLens` `transmute_lens`/`join` to pass narrowed queries to helper functions.
- **32_dynamic**: `ComponentId` and registering components at runtime; `QueryBuilder` dynamic queries; `FilteredEntityRef`/`EntityRef` to read unknown component sets; inspecting an entity's archetype (`world.inspect_entity` or equivalent); inserting a dynamic component by id.
- **33_performance**: tables vs sparse sets and archetype moves (count archetypes before/after toggling a marker); `spawn_batch`; `par_iter` and `ParallelCommands`; contiguous query access; avoiding per-frame change-detection churn; query sorting. Assertions must be on deterministic facts (archetype counts, results), never on timings.
- **34_schedules**: a custom `ScheduleLabel` and `world.run_schedule`; inserting it into the main schedule order; a turn loop that runs a schedule several times per frame; single-threaded vs multi-threaded executor choice; ambiguity detection turned into an error (`ScheduleBuildSettings`); system stepping.
- **35_render_world**: what a `SubApp` is; writing an extract function that copies data from the main world; `bevy_extract` extraction plugins (`ExtractComponent`/`ExtractResource`) tested without a GPU; entity correspondence between worlds; why the render world is cleared/kept each frame. Purely architectural: no shaders.
- **36_puzzle_dungeon**: the capstone, a deterministic roguelike tick: inventory via a custom relationship; damage as observers with propagation; turn order as a custom schedule; a `SystemParam` for map queries; save/restore with reflection or `DynamicWorld`. The last test plays a scripted run to victory.

## Not covered (needs a window, GPU or audio device)

Shaders and materials, the render graph, post-processing, audio playback, windowing,
gamepads and glTF loading are introduced only where their data model can be exercised
headless. Each affected chapter's intro says so and links the matching official examples.
