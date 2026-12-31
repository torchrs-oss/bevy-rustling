# Foundations

Learn the parts every Bevy program is made of: entities, components, systems, queries, resources, commands, schedules and plugins.

Bevy keeps the data of a game in a `World`, which works like a set of tables. An entity is a row, a component is a column, and a system is a function that reads and changes the cells. This part introduces those pieces one at a time and ends with a complete Game of Life. It assumes that you have read [Start here](../0-course/01-start-here.md).

## Chapters

<!-- chapters -->
| | Chapter | What you will do |
| --- | --- | --- |
| 00 | [Hello, ECS](00-intro.md) | Start an app, choose which systems it runs, and spawn an entity with components. |
| 01 | [Entities and Components](01-components.md) | Define components, spawn entities with them, read and change them, and see what happens to an ID after a despawn. |
| 02 | [Systems and the App](02-systems.md) | Write functions that Bevy can run, add them to a schedule, and step an app one frame at a time. |
| 03 | [Queries](03-queries.md) | Find the entities a system works on with data, filters, lookups by ID and pairwise comparisons. |
| 04 | [Resources and Locals](04-resources.md) | Keep data that belongs to no entity of yours in resources, and give a system private memory with `Local`. |
| 05 | [Commands](05-commands.md) | Order entities to be created, changed and despawned, and know when those orders are carried out. |
| 06 | [Ordering and System Sets](06-scheduling.md) | Say which system goes first with `before`, `after`, `chain` and system sets. |
| 07 | [Plugins and App Structure](07-plugins.md) | Pack parts of an app into plugins, give them settings, and collect them in plugin groups. |
| 08 | [Query Conflicts and Borrowing](08-conflicts.md) | Read Bevy's access conflict errors and resolve them with `Without`, `ParamSet` and `get_many_mut`. |
| 09 | [Puzzle: Game of Life](09-puzzle-life.md) | Build Conway's Game of Life in four stages from everything in Part I. |
<!-- /chapters -->
