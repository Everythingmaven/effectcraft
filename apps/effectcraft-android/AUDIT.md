# EffectCraft Android engineering audit

## Repository baseline

Source commit `a5ddc932578a94a826b0ee824ad2719a0e6dd3cd` from `Everythingmaven/effectcraft`. Cargo workspace in Rust 2024 edition with Rust 1.95 declared. Code is MIT OR Apache-2.0. Keep the notices and attribution for bundled assets and dependencies with a distributed package. The launcher uses the app’s existing icon under `assets/app-icon`.

EffectcraftApp defines the compositing workspace, timeline, layer properties and docked panels in `crates/ui-egui`. The desktop wrapper adds native file dialogs, audio and GPU error handling.

Engine, model, keyframe, media, effects, render, GPU and export crates implement the project, keyframes and compositing pipeline. The Android host directly instantiates the existing eframe app, without the desktop wrapper.

The existing desktop executable enters through `apps/effectcraft/src/main.rs`. The Android entry point is `apps/effectcraft-android/src/lib.rs`. The original desktop manifest and entry point are left intact. The pinned egui/eframe and winit forks include NativeActivity support and wgpu surface lifecycle handling. Android uses a single activity with egui viewports embedded. The initial package targets ARM64 and declares minimum API 28 and target API 36. Those SDK values are initial engineering choices pending device testing.

## Project compatibility and data safety

`.ecproj` is versioned JSON. Reuse the project loader and serializer. Test a project with externally referenced footage and confirm that relinking and saving preserve its timing and effect parameters. This change leaves the format schema intact. Verify provider copies and interrupted saves against temporary copies of desktop projects before handling originals.

The Android host routes asynchronous File menu commands through a browser rooted in its private Projects directory. Open accepts `.ecproj` and `.ecprojx`. The browser also handles media, folder, and Save As requests. It checks the final filename before asking to replace an existing file.

On a device, save a composition, close it, and reopen it through File › Open. Test cancellation and replacement, import multiple media files from Projects, and confirm that the composition and footage survive relaunch.

## Build and installation

Use the shared `packaging/android/build-android.sh` in the Everythingmaven SoundCraft fork with the Rust ARM64 Android target, NDK r28c, Android platform 36 and build-tools 36. The installer is applicable when a signed APK has passed the script. Install with `adb -s SERIAL install -r effectcraft-arm64.apk` and launch EffectCraft from the launcher. This host has a separate application ID of `com.everythingmaven.effectcraft`.

The repository includes headless egui project, timeline and audio scrub tests plus GPU and render tests. The device acceptance case is a multilayer composition with animation, a media relink and a rendered export.

## Limitations and remaining work

Add system save and directory selection and migrate panels that still require synchronous desktop pickers. Verify the compositor, GPU failure bridge, and CPAL preview output across lifecycle events, and validate exports with the supported codec set. Review helper processes and third-party extensions for Android availability.

Landscape affords the most workspace room. Android follows the system orientation setting. Below the desktop minimum width, a horizontal scrollbar pans the existing workspace without taking drags from editing tools. On a device, rotate with a document open, check that menus and panels remain reachable, and verify that rotating back preserves the workspace. Touch sizing, gestures, external input and DeX still require verification or implementation. The app’s existing layout is the source of the Android workspace. Phone-sized menu and panel reachability require device tests. Startup, GPU, memory, battery and thermal measurements remain pending.

## Android Files access

Open and Import dialogs offer **Browse Android Files…**. The shared Android callback copies a selected document into the app's private workspace before the existing Rust loader reads it. The copy keeps the original name and uses a unique directory. For projects with relative media links, use **Import Android folder…**, select the folder that contains the project and its media, then open the project from the resulting list. The provider folder is copied as a tree. Links pointing outside that tree or using absolute desktop paths may need relinking. Save and export write to app-private destinations. **Copy a workspace file to Android Files** in the file dialogs publishes a completed file from the workspace root through the system picker.

Use **Save to Android Files…** in Save As. For a single-file render, use the render queue output chooser, then render. The Android picker opens when the render finishes. Completed files are kept under the private workspace’s Android Exports folder and can be sent again from the copy control. Provider writes and cancellation require device verification.

The render queue can publish image sequences to a selected provider folder. Output modules configured with separate paths retain separate destinations. For saved documents that retain a workspace path, regular Save updates the remembered provider document after writing the local recovery file. Providers that cannot grant persistent write access prompt for a destination again. Android application launch and provider behavior still require a device test.

## Verification evidence

- Baseline Cargo dependency resolution passed on the recorded commit.
- The baseline Android host linked for ARM64. The current browser integration passed `cargo check --locked --target aarch64-linux-android`.
- Baseline APK build and signing status is **signed and verified (139.0 MiB)**.
- Manifest and launcher resource check status is **passed**.
- Existing Linux library test status is **68 passed, 0 failed**.
- Workspace formatting passed `cargo fmt --all --check`.
- Existing architecture check status is **passed**.
- Linux desktop compilation status is **check passed**.
- Android device testing remains pending.
- Seven host filesystem tests passed for the Android Projects browser.
- Logs in the workspace root under `effectcraft.android-*.log`, `effectcraft.apk-build.log`, `effectcraft.format-test.log` and `packaging-test.log`. The Android dependency license inventory is in `effectcraft.android-licenses.log`.
