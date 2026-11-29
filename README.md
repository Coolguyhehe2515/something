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
- Android GameActivity launcher and ARM64 APK workflow

## Graphics modes

Press **G** to switch between presets in the desktop prototype.

| Feature | Performance | Ultra |
|---|---:|---:|
| Directional dynamic shadows | Off | On |
| Screen-space reflections | Off | On |
| Screen-space ambient occlusion | Off | On |
| Deferred renderer | On | On |

SSR is a screen-space effect: it can only reflect geometry represented in the current camera view, and transparent materials are not a reliable SSR target. The sample water surface is intentionally opaque and glossy to demonstrate the deferred SSR path.

## Build Android APK

The project includes an Android GameActivity launcher and a GitHub Actions workflow for ARM64 devices.

1. Open the repository's **Actions** tab.
2. Select **Android APK**.
3. Select **Run workflow** on the main branch.
4. Wait for the workflow to finish successfully.
5. Open the run's **Artifacts** section and download **VoxelCraft-Android-ARM64**.

The workflow builds an unsigned debug APK at:

    android/app/build/outputs/apk/debug/app-debug.apk

The APK targets ARM64 (arm64-v8a) and requires Android API 31 or newer. It is suitable for local testing, not Play Store release. A signed release build and additional device testing are still needed.

The workflow also runs automatically when commits are pushed to main.

## Known limitations

This is an early renderer foundation, not a complete survival game:

- Current blocks are individual entities; chunk meshing and streaming are the next major performance task.
- No player physics, touch joystick, mining, block placement, inventory, crafting, hunger, health, or world persistence yet.
- The current Android build is ARM64 only.
- SSR/deferred rendering availability and performance depend on the Android GPU, driver, and graphics backend. Keep Performance mode as the fallback.
- The Android APK workflow has been added, but a successful CI build and physical-device test have not yet been confirmed.

## Run on desktop

    cargo run

## Next milestones

1. Greedy chunk meshing and asynchronous chunk streaming
2. Player controller, gravity, collision and touch look
3. Mining, block placement and block selection
4. Survival inventory, health, hunger and crafting
5. World save/load and signed Android packaging
6. Texture atlas, biome variety, foliage and water animation
