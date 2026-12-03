# EffectCraft Android engineering audit

## Repository baseline

Source commit `a5ddc932578a94a826b0ee824ad2719a0e6dd3cd` from `Everythingmaven/effectcraft`. Cargo workspace in Rust 2024 edition with Rust 1.95 declared. Code is MIT OR Apache-2.0. Keep the notices and attribution for bundled assets and dependencies with a distributed package. The launcher uses the app’s existing icon under `assets/app-icon`.

EffectcraftApp defines the compositing workspace, timeline, layer properties and docked panels in `crates/ui-egui`. The desktop wrapper adds native file dialogs, audio and GPU error handling.

Engine, model, keyframe, media, effects, render, GPU and export crates implement the project, keyframes and compositing pipeline. The Android host directly instantiates the existing eframe app, without the desktop wrapper.

The existing desktop executable enters through `apps/effectcraft/src/main.rs`. The Android entry point is `apps/effectcraft-android/src/lib.rs`. The original desktop manifest and entry point are left intact. The pinned egui/eframe and winit forks include NativeActivity support and wgpu surface lifecycle handling. Android uses a single activity with egui viewports embedded. The initial package targets ARM64 and declares minimum API 28 and target API 36. Those SDK values are initial engineering choices pending device testing.

## Project compatibility and data safety

`.ecproj` is versioned JSON. Reuse the project loader and serializer. Test a project with externally referenced footage and confirm that relinking and saving preserve its timing and effect parameters. This change leaves the format schema intact. Verify provider copies and interrupted saves against temporary copies of desktop projects before handling originals.

## Build and installation

Use the shared `packaging/android/build-android.sh` in the Everythingmaven SoundCraft fork with the Rust ARM64 Android target, NDK r28c, Android platform 36 and build-tools 36. The installer is applicable when a signed APK has passed the script. Install with `adb -s SERIAL install -r effectcraft-arm64.apk` and launch EffectCraft from the launcher. This host has a separate application ID of `com.everythingmaven.effectcraft`.

The repository includes headless egui project, timeline and audio scrub tests plus GPU and render tests. The device acceptance case is a multilayer composition with animation, a media relink and a rendered export.

## Limitations and remaining work

Bridge Android’s document picker, verify the compositor, GPU failure bridge, and CPAL preview output across lifecycle events, and validate exports with the supported codec set. Review helper processes and third-party extensions for Android availability.

The first manifest requests landscape. Portrait panel handling, touch sizing, gestures, external input and DeX still require verification or implementation. The app’s existing layout is the source of the Android workspace. Phone-sized menu and panel reachability require device tests. Startup, GPU, memory, battery and thermal measurements remain pending.

## Verification evidence

- Baseline Cargo dependency resolution passed on the recorded commit.
- ARM64 Android compilation status is **linked**.
- APK build and signing status is **signed and verified (139.0 MiB)**.
- Manifest and launcher resource check status is **passed**.
- Existing Linux library test status is **68 passed, 0 failed**.
- Workspace formatting passed `cargo fmt --all --check`.
- Existing architecture check status is **passed**.
- Linux desktop compilation status is **check passed**.
- Android device testing remains pending.
- Logs in the workspace root under `effectcraft.android-*.log`, `effectcraft.apk-build.log`, `effectcraft.format-test.log` and `packaging-test.log`. The Android dependency license inventory is in `effectcraft.android-licenses.log`.
