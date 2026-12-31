# Beyond the terminal

See which parts of Bevy the course leaves out because they need a window, a graphics card or a speaker, and which official example shows each one.

The course teaches how a Bevy program thinks. It cannot show what one looks like, because the exercises run without a window. This page lists what is missing and where to continue. You can read it at any time, and it is most useful after [The engine](../3-engine/README.md).

## Run an official example

The examples are part of the Bevy repository. Download the version that the course uses:

```console
$ git clone --depth 1 --branch v0.20.1 https://github.com/bevyengine/bevy
$ cd bevy
$ cargo run --example breakout
```

This compiles all of Bevy, with its renderer, so the first run takes longer than the first run of the course. On Linux you need [a few system packages](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md) as well. Some examples need an extra feature, and Cargo names it when it is missing.

## Windows and the game loop

An exercise calls `app.update()` itself. In a game, `DefaultPlugins` opens a window and runs a frame each time the window is drawn.

- [`window_settings`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/window/window_settings.rs) changes the title, the size and the cursor of a window.
- [`clear_color`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/window/clear_color.rs) opens a window and fills it with a colour. It is a good first program with a screen.
- [`multiple_windows`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/window/multiple_windows.rs) draws one scene in two windows.

## Drawing in two dimensions

The chapter [Cameras, Meshes, Sprites, Visibility](../3-engine/23-scene-parts.md) creates the same components that these examples draw.

- [`sprite`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/sprite.rs) shows one image.
- [`sprite_sheet`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/sprite_sheet.rs) plays an animation from the pictures of a sheet.
- [`2d_shapes`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/2d_shapes.rs) draws circles, rectangles and other shapes from meshes.
- [`text2d`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/text2d.rs) puts text into the world.

## Drawing in three dimensions

Materials and lights have an effect only when something is rendered.

- [`3d_scene`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/3d_scene.rs) has a cube, a floor, a light and a camera. It is the smallest complete scene.
- [`lighting`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/lighting.rs) compares the kinds of light.
- [`load_gltf`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/gltf/load_gltf.rs) loads a model that was made in a 3D program.
- [`animated_mesh`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/animation/animated_mesh.rs) plays the animation of such a model. The chapter [Animation](../3-engine/25-animation.md) explains the player it uses.

## Shaders and the renderer

A shader is a program for the graphics card, so a test in a terminal cannot run one. The chapter [Sub-apps and Extraction](../4-advanced/35-render-world.md) builds the bridge that the renderer uses to get its data.

- [`shader_material`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/shader/shader_material.rs) gives a mesh a material with a shader of its own.
- [`animate_shader`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/shader/animate_shader.rs) changes a shader's output over time.
- [`compute_shader_game_of_life`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/shader/compute_shader_game_of_life.rs) runs the Game of Life on the graphics card. Compare it with [yours](../1-foundations/09-puzzle-life.md).

## Sound

The course is silent. Bevy plays sound from an `AudioPlayer` component on an entity.

- [`audio`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/audio/audio.rs) plays one file.
- [`audio_control`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/audio/audio_control.rs) pauses it and changes its volume.
- [`spatial_audio_2d`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/audio/spatial_audio_2d.rs) places a sound to the left or right of the listener.

## Gamepads

The chapter [Input](../3-engine/19-input.md) covers the keyboard and the mouse. A gamepad needs a real device.

- [`gamepad_input`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/gamepad_input.rs) reads its buttons and sticks.

## Tools for development

- [`fps_overlay`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/dev_tools/fps_overlay.rs) shows the frame rate on top of a game.
- [`2d_gizmos`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/gizmos/2d_gizmos.rs) draws lines and shapes that help you see what your systems compute.

## Whole games

- [`breakout`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/showcase/breakout.rs) is a small game in one file. After the course you can read every line of it that is not about drawing.
- [`game_menu`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/showcase/game_menu.rs) has a menu with settings, made from states and user interface nodes.

A good first project is to give one of the puzzles of the course a window. The rules of [Sokoban](../2-control-flow/18-puzzle-sokoban.md) are already tested, so what remains is a camera, a sprite for each crate, and a system that reads the arrow keys.

---

Next: [Foundations](../1-foundations/README.md)
