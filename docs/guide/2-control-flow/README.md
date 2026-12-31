# Control flow and communication

Decide when systems run, let them tell each other what happened, and link entities to one another.

A game has screens, clocks, and things that react to other things. This part covers the tools for that: run conditions, states, time, messages, observers, change detection and relationships. It ends with a complete Sokoban. It assumes that you have finished [Foundations](../1-foundations/README.md).

## Chapters

<!-- chapters -->
| | Chapter | What you will do |
| --- | --- | --- |
| 10 | [Run Conditions](10-run-conditions.md) | Decide whether a system runs at all, with conditions of your own and the ones Bevy provides. |
| 11 | [States](11-states.md) | Move an app between screens with states, and tie systems and entities to the state they belong to. |
| 12 | [Time and Timers](12-time.md) | Move things at the same speed on every computer, and use timers, pauses and the fixed timestep. |
| 13 | [Messages](13-messages.md) | Let systems talk through messages, and know when a message arrives late or is lost. |
| 14 | [Events and Observers](14-observers.md) | Run code at the moment something happens, on one entity or along a chain of them. |
| 15 | [Change Detection](15-change-detection.md) | React only to what was added, changed or removed since a system last ran. |
| 16 | [Hierarchies and Relationships](16-relationships.md) | Link entities into trees with `ChildOf`, walk those trees, and define relationships of your own. |
| 17 | [Required Components, Hooks, Immutability](17-lifecycle.md) | Build rules into components: what they require, what runs when they come and go, and what cannot change. |
| 18 | [Puzzle: Sokoban](18-puzzle-sokoban.md) | Build the crate-pushing puzzle Sokoban in four stages from everything in Part II. |
<!-- /chapters -->
