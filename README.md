# VoxelCraft

A mobile-first vanilla-plus voxel sandbox prototype built with Bevy 0.20 and Rust.

## Current milestone

- Bevy 0.20 3D renderer
- Procedural rolling block terrain prototype
- Grass, dirt and stone materials
- Reflective opaque water test surface
- Ultra and Performance graphics presets
- Dynamic directional shadow maps in Ultra mode
- Built-in screen-space reflections (SSR) in Ultra mode
- Screen-space ambient occlusion in Ultra mode
- Deferred rendering configuration required by Bevy SSR

## Graphics modes

Press **G** to switch between presets in the desktop prototype.

| Feature | Performance | Ultra |
|---|---:|---:|
| Directional dynamic shadows | Off | On |
| Screen-space reflections | Off | On |
| Screen-space ambient occlusion | Off | On |
| Deferred renderer | On | On |

SSR is a screen-space effect: it can only reflect geometry represented in the current camera view, and transparent materials are not a reliable SSR target. The sample water surface is intentionally opaque and glossy to demonstrate the deferred SSR path.

## Android status

The Cargo manifest enables the Android GameActivity backend and ARM64 is the intended first Android target. This repository does **not** yet contain the Android Gradle launcher/wrapper, touch controls, or a signed APK. The project is not currently an installable Android game.

Recommended Android build environment:
- Rust stable
- Android SDK and NDK
- JDK 17
- cargo-ndk
- Bevy Android GameActivity launcher project

## Known limitations

This is an early renderer foundation, not a complete survival game:
- Current blocks are individual entities; chunk meshing and streaming are the next major performance task.
- No player physics, touch joystick, mining, block placement, inventory, crafting, hunger, health, or world persistence yet.
- SSR/deferred rendering availability and performance depend on the Android GPU, driver, and graphics backend. Keep Performance mode as the fallback.
- No build or device test has been run by this initial commit.

## Run on desktop

```bash
cargo run
```

## Next milestones

1. Greedy chunk meshing and asynchronous chunk streaming
2. Player controller, gravity, collision and touch look
3. Mining, block placement and block selection
4. Survival inventory, health, hunger and crafting
5. World save/load and Android packaging
6. Texture atlas, biome variety, foliage and water animation