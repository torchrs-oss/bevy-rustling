# Advanced ECS

Go below the everyday API: write your own system parameters, take the whole world at once, build queries at run time, and control how schedules are executed.

You can write a game without most of this part. You need it to write a library for other Bevy users, an editor or a tool, and to understand what the engine does with your systems. It ends with a small roguelike that uses the whole course. It assumes that you have finished [The engine](../3-engine/README.md).

## Chapters

<!-- chapters -->
| | Chapter | What you will do |
| --- | --- | --- |
| 29 | [Custom System Params and Query Data](29-system-params.md) | Bundle system parameters and query data into types of your own, and write generic systems. |
| 30 | [One-shot Systems, Callbacks, Errors](30-one-shot.md) | Run a system on demand, store one on an entity as a callback, and decide who handles its errors. |
| 31 | [Exclusive Systems and Direct World Access](31-world-access.md) | Work on the whole `World` at once in exclusive systems, and borrow it in pieces. |
| 32 | [Dynamic Components and Queries](32-dynamic.md) | Handle components and queries that are only known while the program runs. |
| 33 | [Storage, Archetypes, Parallelism](33-performance.md) | See how Bevy stores components, what moving an entity costs, and how to spread work over threads. |
| 34 | [Custom Schedules and Executors](34-schedules.md) | Create schedules of your own, run them when you choose, and pick the executor that runs them. |
| 35 | [Sub-apps and Extraction](35-render-world.md) | Copy data from the main world into a second one each frame, as Bevy's renderer does. |
| 36 | [Final Puzzle: The Dungeon Tick](36-puzzle-dungeon.md) | Build a small roguelike in five stages from everything in the course. |
<!-- /chapters -->
