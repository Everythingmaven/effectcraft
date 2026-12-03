#![cfg(target_os = "android")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use effectcraft_ui_egui::EffectcraftApp;
use winit::platform::android::activity::AndroidApp;

// Reuse the desktop host’s CPAL output and mixer integration.
#[path = "../../effectcraft/src/audio_out.rs"]
mod audio_out;

// android-activity calls this Rust symbol from the NativeActivity thread.
#[allow(unsafe_code, reason = "android-activity requires an unmangled entry symbol")]
#[unsafe(no_mangle)]
fn android_main(activity: AndroidApp) {
    let data_dir = activity.internal_data_path();
    let options = eframe::NativeOptions { android_app: Some(activity), ..Default::default() };

    let result = eframe::run_native(
        "EffectCraft",
        options,
        Box::new(move |cc| {
            let gpu_failures = effectcraft_ui_egui::gpu_failure::GpuFailureBridge::new(&cc.egui_ctx);
            if let Some(render_state) = &cc.wgpu_render_state {
                let errors = gpu_failures.clone();
                render_state.device.on_uncaptured_error(std::sync::Arc::new(move |error| {
                    errors.report(&format!("Uncaptured GPU error: {error}"), false);
                }));
                let device_loss = gpu_failures.clone();
                render_state.device.set_device_lost_callback(move |reason, message| {
                    device_loss.report(&format!("GPU device lost ({reason:?}): {message}"), true);
                });
            }
            let mut session = effectcraft_host::session();
            // Desktop helper executables have no Android package or ABI.
            session.helpers = None;
            session.models_dir = data_dir.as_ref().map(|dir| dir.join("models"));
            session.plugins_dir = data_dir.as_ref().map(|dir| dir.join("Plug-ins"));
            session.check_footage_on_open = true;
            session.autosave.background = true;
            if let Some(dir) = data_dir {
                session.config = Some(std::sync::Arc::new(effectcraft_engine::config::DirConfig::new(dir)));
            }
            session.load_settings();
            let recovery = session.begin_recovery();
            let mut app = EffectcraftApp::new(session);
            app.set_gpu_failure_bridge(gpu_failures);
            app.hooks.audio_device = Some(Box::new(audio_out::open));
            app.hooks.audio_devices = Some(Box::new(audio_out::devices));
            if let Some(recovery) = recovery {
                app.offer_recovery(recovery);
            }
            Ok(Box::new(app))
        }),
    );

    if let Err(error) = result {
        log::error!("EffectCraft Android startup failed: {error}");
    }
}
