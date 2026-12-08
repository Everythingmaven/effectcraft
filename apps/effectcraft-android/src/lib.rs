#![cfg(target_os = "android")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use effectcraft_ui_egui::EffectcraftApp;
use eframe::egui;
use winit::platform::android::activity::AndroidApp;

mod files_bridge;
mod project_dialog;
mod project_paths;

struct ProviderServices;

impl effectcraft_engine::Services for ProviderServices {
    fn read_file(&self, path: &str) -> std::io::Result<Vec<u8>> {
        effectcraft_engine::FsServices.read_file(path)
    }

    fn read_file_bounded(&self, path: &str, max: u64) -> std::io::Result<Vec<u8>> {
        effectcraft_engine::FsServices.read_file_bounded(path, max)
    }

    fn write_file(&self, path: &str, data: &[u8]) -> std::io::Result<()> {
        effectcraft_engine::FsServices.write_file(path, data)?;
        files_bridge::provider_save_finished(std::path::Path::new(path))
    }

    fn render_written(&self, path: &str, sequence: bool) -> std::io::Result<()> {
        let path = std::path::Path::new(path);
        if sequence { files_bridge::provider_export_finished(path) } else { files_bridge::provider_save_finished(path) }
    }
}

struct AndroidEditor {
    app: EffectcraftApp,
    picker: project_dialog::ProjectDialog,
}

impl eframe::App for AndroidEditor {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.app.raw_input_hook(ctx, input);
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // Keep the original workspace layout and tool order on narrow windows.
        // Dragging the scrollbar pans the workspace. Pointer drags inside it still go to the editor.
        const WORKSPACE_WIDTH: f32 = 960.0;
        if ui.available_width() < WORKSPACE_WIDTH {
            ui.scope(|ui| {
                // Reserve room under the status bar for the workspace scroll handle.
                ui.spacing_mut().scroll.floating = false;
                egui::ScrollArea::horizontal()
                    .id_salt("android-workspace")
                    .scroll_source(egui::scroll_area::ScrollSource::SCROLL_BAR)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(WORKSPACE_WIDTH);
                        self.app.ui(ui, frame);
                    });
            });
        } else {
            self.app.ui(ui, frame);
        }
        self.picker.show(ui.ctx());
    }

    fn on_exit(&mut self) {
        self.app.on_exit();
    }
}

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
            let dir = data_dir.ok_or_else(|| std::io::Error::other("EffectCraft could not find its Android data directory."))?;
            let projects = dir.join("Projects");
            std::fs::create_dir_all(&projects)?;
            let projects = projects.canonicalize()?;
            let (picker, file_dialog_async) = project_dialog::ProjectDialog::new(projects.clone());
            let mut session = effectcraft_host::session();
            session.services = std::sync::Arc::new(ProviderServices);
            // Desktop helper executables have no Android package or ABI.
            session.helpers = None;
            session.models_dir = Some(dir.join("models"));
            session.plugins_dir = Some(dir.join("Plug-ins"));
            session.check_footage_on_open = true;
            session.autosave.background = true;
            session.config = Some(std::sync::Arc::new(effectcraft_engine::config::DirConfig::new(dir)));
            session.load_settings();
            let recovery = session.begin_recovery();
            let mut app = EffectcraftApp::new(session);
            app.hooks.file_dialog_async = Some(file_dialog_async);
            app.hooks.pick_save_file = Some(Box::new(move |suggested, _ext| {
                let name = std::path::Path::new(suggested).file_name()?.to_str()?;
                match files_bridge::provider_save_path(&projects, name) {
                    Ok(path) => Some(path.to_string_lossy().into_owned()),
                    Err(error) => {
                        log::error!("Could not prepare Android render output: {error}");
                        None
                    }
                }
            }));
            app.set_gpu_failure_bridge(gpu_failures);
            app.hooks.audio_device = Some(Box::new(audio_out::open));
            app.hooks.audio_devices = Some(Box::new(audio_out::devices));
            if let Some(recovery) = recovery {
                app.offer_recovery(recovery);
            }
            Ok(Box::new(AndroidEditor { app, picker }))
        }),
    );

    if let Err(error) = result {
        log::error!("EffectCraft Android startup failed: {error}");
    }
}
