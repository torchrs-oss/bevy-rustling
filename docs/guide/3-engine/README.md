# The engine

Work with the parts of Bevy that make it a game engine: input, transforms, assets, cameras, user interfaces, animation and scenes.

Nothing in this part is drawn on a screen. A camera, a mesh and a button are data on entities, so the tests can check them without a window. The page [Beyond the terminal](../0-course/04-beyond-the-terminal.md) lists the official examples that show the same things on a screen. This part assumes that you have finished [Control flow and communication](../2-control-flow/README.md).

## Chapters

<!-- chapters -->
| | Chapter | What you will do |
| --- | --- | --- |
| 19 | [Input](19-input.md) | Read the keyboard and the mouse, and keep the actions of a game apart from its buttons. |
| 20 | [Transforms](20-transforms.md) | Place, turn and scale entities, nest them, and convert between local space and world space. |
| 21 | [Math, Shapes, Curves, Color](21-math.md) | Use Bevy's vectors, rotations, shapes, ray casts, easing curves and colour spaces. |
| 22 | [Assets](22-assets.md) | Store, share and load assets through handles, and teach Bevy a file format of your own. |
| 23 | [Cameras, Meshes, Sprites, Visibility](23-scene-parts.md) | Describe cameras, meshes, sprites and lights as data on entities, and control what is visible. |
| 24 | [UI, Widgets, Picking](24-ui.md) | Lay out a user interface, style its text, and make it work with a pointer and with the keyboard. |
| 25 | [Animation](25-animation.md) | Write animation clips from curves, play and blend them, and fire events from inside a clip. |
| 26 | [Reflection](26-reflection.md) | Inspect and change values whose types you do not know, by the names of their fields. |
| 27 | [Scenes: BSN and World Serialization](27-scenes.md) | Describe entities with `bsn!`, combine such scenes, and save a world to text and load it again. |
| 28 | [Tasks, Diagnostics, Logging](28-tasks.md) | Do slow work on background threads, record diagnostics, and log at the right level. |
<!-- /chapters -->
