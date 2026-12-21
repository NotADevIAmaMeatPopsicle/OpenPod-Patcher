#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backend;
mod bootscreen;
mod catalog;
mod linux_catalog;

use backend::{
    save_config, spawn_aot_optimize, spawn_app_job, spawn_backup, spawn_convert_bootscreen,
    spawn_download_platform_tools, spawn_extract_bios_splash, spawn_fetch_sdr_posts,
    spawn_flash_bios_splash, spawn_import_steamdeckrepo, spawn_install_bootanimation,
    spawn_install_or_upgrade, spawn_linux_action, spawn_linux_software_job, spawn_linux_ssh_test,
    spawn_quick_action, spawn_restore, spawn_restore_bios_splash, spawn_restore_bootanimation,
    spawn_wifi_adb_connect, start_poller, DeviceMode, JobStatus, LinuxFlavor, LogLevel,
    SharedState,
};
use bootscreen::{
    is_video_extension, validate_bootanimation_zip, BootAnimSummary, BootLoopMode, BootResolution,
    ScaleMode,
};
use catalog::catalog;
use eframe::egui::{self, Color32, Margin, RichText, Rounding, Sense, Stroke, Vec2};
use linux_catalog::{build_linux_provision_script, linux_catalog, LinuxItemKind};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Dashboard,
    Apps,
    Bootscreen,
    Tweaks,
    Backup,
    Settings,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum BootSubTab {
    Repo,
    Local,
    Bios,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum OsTarget {
    Android15Tv,
    LinuxDesktop,
    LinuxServer,
    WindowsArm64Wip,
}

/// Cohesive Concept 1 visual tokens for both Light (default) and Dark themes.
#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    canvas: Color32,
    surface: Color32,
    surface_soft: Color32,
    border: Color32,
    text: Color32,
    muted: Color32,
    sage: Color32,
    sage_soft: Color32,
    sage_border: Color32,
    sky: Color32,
    sky_soft: Color32,
    sky_border: Color32,
    amber: Color32,
    amber_soft: Color32,
    amber_border: Color32,
    danger: Color32,
    danger_soft: Color32,
    hero_bg: Color32,
    hero_border: Color32,
    hero_text: Color32,
    hero_muted: Color32,
}

impl Palette {
    fn new(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                canvas: Color32::from_rgb(16, 19, 18),
                surface: Color32::from_rgb(29, 35, 33),
                surface_soft: Color32::from_rgb(41, 49, 46),
                border: Color32::from_rgb(68, 82, 76),
                text: Color32::from_rgb(242, 246, 243),
                muted: Color32::from_rgb(176, 190, 183),
                sage: Color32::from_rgb(54, 142, 99),
                sage_soft: Color32::from_rgb(31, 56, 44),
                sage_border: Color32::from_rgb(66, 118, 92),
                sky: Color32::from_rgb(128, 190, 246),
                sky_soft: Color32::from_rgb(30, 48, 66),
                sky_border: Color32::from_rgb(68, 110, 152),
                amber: Color32::from_rgb(232, 174, 72),
                amber_soft: Color32::from_rgb(58, 46, 25),
                amber_border: Color32::from_rgb(128, 100, 52),
                danger: Color32::from_rgb(228, 98, 98),
                danger_soft: Color32::from_rgb(62, 30, 30),
                hero_bg: Color32::from_rgb(20, 24, 23),
                hero_border: Color32::from_rgb(72, 88, 81),
                hero_text: Color32::from_rgb(244, 248, 246),
                hero_muted: Color32::from_rgb(176, 190, 183),
            }
        } else {
            Self {
                dark: false,
                canvas: Color32::from_rgb(244, 245, 242),
                surface: Color32::from_rgb(255, 255, 255),
                surface_soft: Color32::from_rgb(245, 246, 243),
                border: Color32::from_rgb(228, 231, 226),
                text: Color32::from_rgb(28, 35, 32),
                muted: Color32::from_rgb(106, 117, 112),
                sage: Color32::from_rgb(61, 127, 93),
                sage_soft: Color32::from_rgb(230, 244, 236),
                sage_border: Color32::from_rgb(196, 226, 209),
                sky: Color32::from_rgb(52, 114, 174),
                sky_soft: Color32::from_rgb(232, 242, 252),
                sky_border: Color32::from_rgb(198, 220, 244),
                amber: Color32::from_rgb(168, 108, 18),
                amber_soft: Color32::from_rgb(253, 245, 230),
                amber_border: Color32::from_rgb(243, 223, 181),
                danger: Color32::from_rgb(198, 68, 68),
                danger_soft: Color32::from_rgb(253, 235, 235),
                hero_bg: Color32::from_rgb(20, 24, 23),
                hero_border: Color32::from_rgb(38, 46, 43),
                hero_text: Color32::from_rgb(244, 247, 245),
                hero_muted: Color32::from_rgb(154, 168, 161),
            }
        }
    }
}

struct PodToolApp {
    state: Arc<Mutex<SharedState>>,
    tab: Tab,
    boot_sub: BootSubTab,
    os_target: OsTarget,
    selected_serial: String,
    wifi_ip_input: String,
    top_search: String,
    app_cat_filter: String,
    install_apps_on_flash: bool,
    selected_app_ids: HashSet<String>,
    selected_linux_ids: HashSet<String>,
    linux_ssh_host: String,
    linux_ssh_user: String,
    linux_ssh_pass: String,
    force_redownload: bool,
    bk_boot: bool,
    bk_recovery: bool,
    bk_splash: bool,
    bk_persist: bool,
    bk_modem: bool,
    bk_bluetooth: bool,
    bk_aboot: bool,
    selected_backup_idx: usize,
    restore_sensitive: bool,
    confirm_sensitive: bool,
    show_logs: bool,
    last_job_running: bool,
    brand_icon: Option<egui::TextureHandle>,
    pod_hero_tex: Option<egui::TextureHandle>,
    sdr_search: String,
    sdr_sort: String,
    sdr_page: u32,
    sdr_url_input: String,
    sdr_loaded_once: bool,
    sdr_textures: HashMap<String, egui::TextureHandle>,
    bios_preview_path: String,
    bios_preview_tex: Option<egui::TextureHandle>,
    zip_summary_cache: (String, Option<Result<BootAnimSummary, String>>),
}

impl PodToolApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let brand_icon = load_brand_texture(&cc.egui_ctx);
        let pod_hero_tex = load_hero_texture(&cc.egui_ctx);
        let state = Arc::new(Mutex::new(SharedState::new()));
        start_poller(Arc::clone(&state));
        let mut selected_app_ids = HashSet::new();
        for app in catalog() {
            if app.vanilla_default {
                selected_app_ids.insert(app.id.to_string());
            }
        }
        let mut selected_linux_ids = HashSet::new();
        for item in linux_catalog() {
            if item.desktop_default {
                selected_linux_ids.insert(item.id.to_string());
            }
        }
        let wifi_ip_input = state.lock().unwrap().config.last_wifi_adb_ip.clone();
        Self {
            state,
            tab: Tab::Dashboard,
            boot_sub: BootSubTab::Repo,
            os_target: OsTarget::Android15Tv,
            selected_serial: String::new(),
            wifi_ip_input,
            top_search: String::new(),
            app_cat_filter: "All".into(),
            install_apps_on_flash: true,
            selected_app_ids,
            selected_linux_ids,
            linux_ssh_host: "sp8096-desktop.local".into(),
            linux_ssh_user: "pod".into(),
            linux_ssh_pass: "pod".into(),
            force_redownload: false,
            bk_boot: true,
            bk_recovery: true,
            bk_splash: true,
            bk_persist: true,
            bk_modem: true,
            bk_bluetooth: true,
            bk_aboot: false,
            selected_backup_idx: 0,
            restore_sensitive: false,
            confirm_sensitive: false,
            show_logs: false,
            last_job_running: false,
            brand_icon,
            pod_hero_tex,
            sdr_search: String::new(),
            sdr_sort: "trending".into(),
            sdr_page: 1,
            sdr_url_input: String::new(),
            sdr_loaded_once: false,
            sdr_textures: HashMap::new(),
            bios_preview_path: String::new(),
            bios_preview_tex: None,
            zip_summary_cache: (String::new(), None),
        }
    }

    fn apply_theme(ctx: &egui::Context, p: Palette) {
        let mut visuals = if p.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = p.canvas;
        visuals.window_fill = p.surface;
        visuals.extreme_bg_color = p.surface_soft;
        visuals.faint_bg_color = p.surface_soft;
        visuals.override_text_color = Some(p.text);
        visuals.widgets.noninteractive.bg_fill = p.surface;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
        visuals.widgets.inactive.bg_fill = p.surface_soft;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.hovered.bg_fill = if p.dark {
            Color32::from_rgb(42, 51, 48)
        } else {
            Color32::from_rgb(236, 239, 234)
        };
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.sage);
        visuals.widgets.active.bg_fill = p.sage_soft;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.sage);
        visuals.selection.bg_fill = p.sage;
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.window_rounding = Rounding::same(14.0);
        visuals.widgets.noninteractive.rounding = Rounding::same(10.0);
        visuals.widgets.inactive.rounding = Rounding::same(9.0);
        visuals.widgets.hovered.rounding = Rounding::same(9.0);
        visuals.widgets.active.rounding = Rounding::same(9.0);
        ctx.set_visuals(visuals);
    }
}

fn white_card(p: Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(16.0))
        .inner_margin(Margin::same(16.0))
}

fn sub_card(p: Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface_soft)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::same(12.0))
}

fn pill(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(99.0))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(fg));
        });
}

fn dot_pill(ui: &mut egui::Ui, dot: Color32, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(99.0))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (r, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 3.2, dot);
                ui.label(RichText::new(text).size(11.0).strong().color(fg));
            });
        });
}

fn primary_btn(ui: &mut egui::Ui, enabled: bool, label: &str, bg: Color32, fg: Color32, size: Vec2) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let fill = if !enabled {
        Color32::from_gray(180).gamma_multiply(0.25)
    } else if resp.hovered() {
        bg.gamma_multiply(0.90)
    } else {
        bg
    };
    let text_col = if enabled { fg } else { Color32::GRAY };
    ui.painter().rect_filled(rect, Rounding::same(10.0), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(12.5),
        text_col,
    );
    enabled && resp.clicked()
}

fn soft_btn(ui: &mut egui::Ui, enabled: bool, label: &str, p: Palette, size: Vec2) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let fill = if enabled && resp.hovered() {
        if p.dark { Color32::from_rgb(42, 51, 48) } else { Color32::from_rgb(236, 239, 234) }
    } else {
        p.surface_soft
    };
    let stroke_col = if enabled && resp.hovered() { p.sage } else { p.border };
    let text_col = if enabled { p.text } else { p.muted };
    ui.painter().rect(rect, Rounding::same(10.0), fill, Stroke::new(1.0_f32, stroke_col));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(12.0),
        text_col,
    );
    enabled && resp.clicked()
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn draw_stage_track(ui: &mut egui::Ui, p: Palette, progress: f32, job_status: &JobStatus) {
    let stages = ["Boot", "Recovery", "System", "Verify"];
    let thresholds = [0.15_f32, 0.30, 0.65, 0.99];
    let width = ui.available_width().max(260.0);
    let height = 46.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);

    let y = rect.top() + 14.0;
    let pad = 28.0;
    let x0 = rect.left() + pad;
    let x1 = rect.right() - pad;
    let span = (x1 - x0).max(10.0);

    // Base track
    painter.line_segment(
        [egui::pos2(x0, y), egui::pos2(x1, y)],
        Stroke::new(5.0_f32, p.surface_soft),
    );

    // Active progress fill
    let frac = match job_status {
        JobStatus::Done => 1.0,
        JobStatus::Idle => 0.0,
        _ => progress.clamp(0.0, 1.0),
    };
    if frac > 0.0 {
        let fx = x0 + span * frac;
        let col = if *job_status == JobStatus::Error {
            p.danger
        } else if frac > 0.6 {
            p.sky
        } else {
            p.sage
        };
        painter.line_segment([egui::pos2(x0, y), egui::pos2(fx, y)], Stroke::new(5.0_f32, col));
    }

    for (i, label) in stages.iter().enumerate() {
        let t = i as f32 / (stages.len() - 1) as f32;
        let cx = x0 + span * t;
        let done = *job_status == JobStatus::Done || progress >= thresholds[i];
        let active = *job_status == JobStatus::Running && !done && (i == 0 || progress >= thresholds[i - 1]);
        let fill = if done {
            if i >= 2 { p.sky } else { p.sage }
        } else if active {
            p.sage
        } else {
            p.surface
        };
        let stroke = if done || active {
            Stroke::NONE
        } else {
            Stroke::new(1.5_f32, p.border)
        };
        painter.circle(egui::pos2(cx, y), 9.0, fill, stroke);
        if done {
            // Crisp vector checkmark (avoids missing Unicode glyphs)
            let p1 = egui::pos2(cx - 3.6, y + 0.2);
            let p2 = egui::pos2(cx - 0.8, y + 3.0);
            let p3 = egui::pos2(cx + 4.0, y - 2.6);
            painter.line_segment([p1, p2], Stroke::new(1.8_f32, Color32::WHITE));
            painter.line_segment([p2, p3], Stroke::new(1.8_f32, Color32::WHITE));
        } else if active {
            painter.circle_filled(egui::pos2(cx, y), 3.2, Color32::WHITE);
        }
        painter.text(
            egui::pos2(cx, y + 22.0),
            egui::Align2::CENTER_CENTER,
            *label,
            egui::FontId::proportional(11.5),
            if done || active { p.text } else { p.muted },
        );
    }
}

impl eframe::App for PodToolApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(400));

        let (dark, checks, devices, backups, job_status, job_step, job_progress, job_checks, logs, cfg_snap) = {
            let s = self.state.lock().unwrap();
            (
                s.config.dark_mode,
                s.checks.clone(),
                s.devices.clone(),
                s.backups.clone(),
                s.job_status.clone(),
                s.job_step.clone(),
                s.job_progress,
                s.job_checks.clone(),
                s.logs.clone(),
                s.config.clone(),
            )
        };

        let p = Palette::new(dark);
        Self::apply_theme(ctx, p);

        let busy = job_status == JobStatus::Running;
        // Auto-expand bottom log drawer when a job starts or fails
        if busy && !self.last_job_running {
            self.show_logs = true;
        }
        if job_status == JobStatus::Error && self.last_job_running {
            self.show_logs = true;
        }
        self.last_job_running = busy;

        // Keep selected_serial synced to connected devices
        if !devices.is_empty() && !devices.iter().any(|d| d.serial == self.selected_serial) {
            self.selected_serial = devices[0].serial.clone();
        } else if devices.is_empty() {
            self.selected_serial.clear();
        }
        let active_dev = devices.iter().find(|d| d.serial == self.selected_serial).cloned();
        let active_serial = active_dev.as_ref().map(|d| d.serial.clone());
        let is_android = active_dev.as_ref().map(|d| d.mode == DeviceMode::Android).unwrap_or(false);
        let has_dev = active_dev.is_some();

        // Hide Device Tweaks tab if user drops back to Easy Mode
        if !cfg_snap.advanced_mode && self.tab == Tab::Tweaks {
            self.tab = Tab::Dashboard;
        }

        // Refresh BIOS preview texture if path changed
        let bios_path_now = cfg_snap.bios_splash_path.trim().to_string();
        if self.bios_preview_path != bios_path_now {
            self.bios_preview_path = bios_path_now.clone();
            self.bios_preview_tex = if !bios_path_now.is_empty() {
                fs::read(&bios_path_now)
                    .ok()
                    .and_then(|b| load_texture_from_bytes(ctx, "bios_splash_preview", &b))
            } else {
                None
            };
        }

        // Refresh cached bootanimation.zip summary if path changed
        let boot_path_trimmed = cfg_snap.bootanimation_path.trim().to_string();
        if self.zip_summary_cache.0 != boot_path_trimmed {
            let summary = if boot_path_trimmed.is_empty() {
                None
            } else {
                Some(validate_bootanimation_zip(&PathBuf::from(&boot_path_trimmed)))
            };
            self.zip_summary_cache = (boot_path_trimmed.clone(), summary);
        }

        // --- LEFT SIDEBAR (Concept 1: Pure white, airy, generous spacing) ---
        egui::SidePanel::left("sidebar")
            .exact_width(218.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(16.0, 18.0)),
            )
            .show(ctx, |ui| {
                // Brand mark
                ui.horizontal(|ui| {
                    if let Some(ref tex) = self.brand_icon {
                        ui.add(
                            egui::Image::new((tex.id(), Vec2::splat(34.0)))
                                .rounding(Rounding::same(9.0)),
                        );
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new("OpenPod Patcher").size(15.0).strong().color(p.text));
                        ui.label(RichText::new("SP8096 Utility").size(11.0).color(p.muted));
                    });
                });

                ui.add_space(18.0);

                // Easy / Advanced segmented pill switch
                egui::Frame::none()
                    .fill(p.surface_soft)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .rounding(Rounding::same(99.0))
                    .inner_margin(Margin::same(3.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            let adv = cfg_snap.advanced_mode;
                            let easy_clicked = ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Easy")
                                            .size(12.0)
                                            .strong()
                                            .color(if !adv { Color32::WHITE } else { p.muted }),
                                    )
                                    .fill(if !adv { p.sage } else { Color32::TRANSPARENT })
                                    .stroke(Stroke::NONE)
                                    .rounding(Rounding::same(99.0))
                                    .min_size(Vec2::new(88.0, 26.0)),
                                )
                                .clicked();
                            let adv_clicked = ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Advanced")
                                            .size(12.0)
                                            .strong()
                                            .color(if adv { Color32::WHITE } else { p.muted }),
                                    )
                                    .fill(if adv { p.sky } else { Color32::TRANSPARENT })
                                    .stroke(Stroke::NONE)
                                    .rounding(Rounding::same(99.0))
                                    .min_size(Vec2::new(88.0, 26.0)),
                                )
                                .clicked();
                            if easy_clicked && adv {
                                let mut s = self.state.lock().unwrap();
                                s.config.advanced_mode = false;
                                save_config(&s.config);
                            }
                            if adv_clicked && !adv {
                                let mut s = self.state.lock().unwrap();
                                s.config.advanced_mode = true;
                                save_config(&s.config);
                            }
                        });
                    });

                ui.add_space(18.0);

                // Clean monochrome nav items
                let apps_lbl = if matches!(self.os_target, OsTarget::LinuxDesktop | OsTarget::LinuxServer) {
                    "Linux Apps & Docker"
                } else {
                    "Apps & Stacks"
                };
                let mut nav_items = vec![
                    (Tab::Dashboard, "Dashboard & Flash"),
                    (Tab::Apps, apps_lbl),
                    (Tab::Bootscreen, "Boot & BIOS"),
                ];
                if cfg_snap.advanced_mode {
                    nav_items.push((Tab::Tweaks, "Device Tweaks"));
                }
                nav_items.push((Tab::Backup, "Backup & Restore"));
                nav_items.push((Tab::Settings, "Settings"));

                for (t, lbl) in nav_items {
                    let selected = self.tab == t;
                    let fill = if selected { p.sage_soft } else { Color32::TRANSPARENT };
                    let fg = if selected {
                        if p.dark { p.sage } else { Color32::from_rgb(33, 102, 70) }
                    } else {
                        p.text
                    };
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(186.0, 36.0), Sense::click());
                    let bg = if selected {
                        fill
                    } else if resp.hovered() {
                        p.surface_soft
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, Rounding::same(10.0), bg);
                    ui.painter().text(
                        egui::pos2(rect.left() + 14.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        lbl,
                        egui::FontId::proportional(13.0),
                        fg,
                    );
                    if resp.clicked() {
                        self.tab = t;
                    }
                    ui.add_space(3.0);
                }

                // Bottom tactile Light | Dark pill switch
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(4.0);
                    egui::Frame::none()
                        .fill(p.surface_soft)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .rounding(Rounding::same(99.0))
                        .inner_margin(Margin::same(3.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                let light_clicked = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Light")
                                                .size(11.5)
                                                .strong()
                                                .color(if !dark { p.text } else { p.muted }),
                                        )
                                        .fill(if !dark { p.surface } else { Color32::TRANSPARENT })
                                        .stroke(if !dark { Stroke::new(1.0_f32, p.border) } else { Stroke::NONE })
                                        .rounding(Rounding::same(99.0))
                                        .min_size(Vec2::new(86.0, 26.0)),
                                    )
                                    .clicked();
                                let dark_clicked = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Dark")
                                                .size(11.5)
                                                .strong()
                                                .color(if dark { p.text } else { p.muted }),
                                        )
                                        .fill(if dark { p.surface } else { Color32::TRANSPARENT })
                                        .stroke(if dark { Stroke::new(1.0_f32, p.border) } else { Stroke::NONE })
                                        .rounding(Rounding::same(99.0))
                                        .min_size(Vec2::new(86.0, 26.0)),
                                    )
                                    .clicked();
                                if light_clicked && dark {
                                    let mut s = self.state.lock().unwrap();
                                    s.config.dark_mode = false;
                                    save_config(&s.config);
                                }
                                if dark_clicked && !dark {
                                    let mut s = self.state.lock().unwrap();
                                    s.config.dark_mode = true;
                                    save_config(&s.config);
                                }
                            });
                        });
                });
            });

        // --- BOTTOM COLLAPSIBLE STATUS BAR ---
        egui::TopBottomPanel::bottom("status_bar")
            .resizable(self.show_logs)
            .min_height(if self.show_logs { 170.0 } else { 38.0 })
            .frame(
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(16.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (dot_col, st_txt) = match job_status {
                        JobStatus::Idle => (p.sage, "Ready • Idle"),
                        JobStatus::Running => (p.sky, "Running"),
                        JobStatus::Done => (p.sage, "Completed"),
                        JobStatus::Error => (p.danger, "Error"),
                    };
                    let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(dot_r.center(), 4.0, dot_col);
                    ui.label(RichText::new(st_txt).size(12.0).strong().color(p.text));
                    if job_status != JobStatus::Idle {
                        ui.label(RichText::new(format!("• {}", job_step)).size(12.0).color(p.muted));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if soft_btn(ui, true, if self.show_logs { "Hide Log" } else { "Show Log" }, p, Vec2::new(78.0, 24.0)) {
                            self.show_logs = !self.show_logs;
                        }
                        if busy {
                            ui.label(RichText::new(format!("{}%", (job_progress * 100.0) as i32)).size(11.5).color(p.muted));
                        }
                    });
                });

                if self.show_logs {
                    ui.add_space(6.0);
                    ui.add(egui::ProgressBar::new(job_progress).desired_height(6.0).animate(busy));
                    if !job_checks.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for c in &job_checks {
                                pill(
                                    ui,
                                    &format!("{}: {}", if c.ok { "PASS" } else { "FAIL" }, c.name),
                                    if c.ok { p.sage_soft } else { p.danger_soft },
                                    if c.ok { p.sage } else { p.danger },
                                );
                            }
                        });
                    }
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for entry in &logs {
                                let col = match entry.level {
                                    LogLevel::Ok => p.sage,
                                    LogLevel::Warn => p.amber,
                                    LogLevel::Error => p.danger,
                                    LogLevel::Info => p.muted,
                                };
                                ui.label(
                                    RichText::new(format!("[{}] {}", entry.ts, entry.msg))
                                        .monospace()
                                        .size(11.0)
                                        .color(col),
                                );
                            }
                        });
                }
            });

        // --- CENTRAL WORKSPACE ---
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(p.canvas).inner_margin(Margin::same(16.0)))
            .show(ctx, |ui| {
                // Clean white rounded TOP BAR
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .rounding(Rounding::same(14.0))
                    .inner_margin(Margin::symmetric(14.0, 9.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("os_target_top")
                                .width(156.0)
                                .selected_text(match self.os_target {
                                    OsTarget::Android15Tv => "Android 15 TV",
                                    OsTarget::LinuxDesktop => "Linux Desktop",
                                    OsTarget::LinuxServer => "Linux Server",
                                    OsTarget::WindowsArm64Wip => "Win ARM64 (WIP)",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.os_target, OsTarget::Android15Tv, "Android 15 TV (Active)");
                                    ui.selectable_value(&mut self.os_target, OsTarget::LinuxDesktop, "Linux Desktop (Debian 12 XFCE)");
                                    ui.selectable_value(&mut self.os_target, OsTarget::LinuxServer, "Linux Server (Docker)");
                                    ui.selectable_value(&mut self.os_target, OsTarget::WindowsArm64Wip, "Windows ARM64 (WIP)");
                                });

                            ui.add_space(10.0);
                            let search_hint = match self.tab {
                                Tab::Bootscreen => "Search steamdeckrepo.com...",
                                Tab::Apps => "Search vetted apps...",
                                _ => "Search apps or bootscreens...",
                            };
                            let search_w = (ui.available_width() - 180.0).max(160.0).min(380.0);
                            let sresp = ui.add(
                                egui::TextEdit::singleline(&mut self.top_search)
                                    .hint_text(search_hint)
                                    .desired_width(search_w)
                                    .margin(Margin::symmetric(10.0, 6.0)),
                            );
                            if sresp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                if !self.top_search.trim().is_empty() && self.tab == Tab::Dashboard {
                                    self.sdr_search = self.top_search.clone();
                                    self.sdr_page = 1;
                                    self.tab = Tab::Bootscreen;
                                    self.boot_sub = BootSubTab::Repo;
                                    spawn_fetch_sdr_posts(
                                        Arc::clone(&self.state),
                                        1,
                                        self.sdr_sort.clone(),
                                        self.sdr_search.clone(),
                                    );
                                } else if self.tab == Tab::Bootscreen {
                                    self.sdr_search = self.top_search.clone();
                                    self.sdr_page = 1;
                                    self.boot_sub = BootSubTab::Repo;
                                    spawn_fetch_sdr_posts(
                                        Arc::clone(&self.state),
                                        1,
                                        self.sdr_sort.clone(),
                                        self.sdr_search.clone(),
                                    );
                                }
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if let Some(ref d) = active_dev {
                                    let fg = if d.mode == DeviceMode::Fastboot {
                                        p.amber
                                    } else if p.dark {
                                        p.sage
                                    } else {
                                        Color32::from_rgb(33, 102, 70)
                                    };
                                    dot_pill(
                                        ui,
                                        if d.mode == DeviceMode::Fastboot { p.amber } else { p.sage },
                                        &format!("Pod {}", d.serial),
                                        if d.mode == DeviceMode::Fastboot { p.amber_soft } else { p.sage_soft },
                                        fg,
                                    );
                                } else {
                                    dot_pill(ui, p.muted, "No Pod Detected", p.surface_soft, p.muted);
                                }
                            });
                        });
                    });

                ui.add_space(14.0);

                // Windows USB driver warning banner (only if needed)
                if !checks.driver_warnings.is_empty() {
                    egui::Frame::none()
                        .fill(p.amber_soft)
                        .stroke(Stroke::new(1.0_f32, p.amber_border))
                        .rounding(Rounding::same(12.0))
                        .inner_margin(Margin::symmetric(12.0, 8.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Windows USB driver needed for {}. Open Device Manager -> Update driver -> Android Bootloader Interface.",
                                    checks.driver_warnings.join(", ")
                                ))
                                .size(12.0)
                                .color(p.amber),
                            );
                        });
                    ui.add_space(10.0);
                }

                // TWO-COLUMN CONCEPT 1 BODY: Main left/center + persistent Right Hardware Column
                let total_w = (ui.available_width() - 14.0).max(400.0);
                let show_right_col = total_w >= 720.0 && matches!(self.tab, Tab::Dashboard | Tab::Bootscreen);
                let col_gap = 16.0;
                let right_w = 252.0;
                let left_w = if show_right_col {
                    (total_w - right_w - col_gap).max(360.0)
                } else {
                    total_w
                };

                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        // Zero hidden item_spacing so our column math is exact (prevents right-edge cutoff)
                        ui.spacing_mut().item_spacing.x = 0.0;

                        // LEFT / MAIN COLUMN (explicit top_down layout so children stack vertically!)
                        ui.allocate_ui_with_layout(
                            Vec2::new(left_w, 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(left_w);
                                match self.tab {
                                    Tab::Dashboard => {
                                        self.render_dashboard(ui, p, &checks, &cfg_snap, busy, active_dev.as_ref(), has_dev, is_android);
                                    }
                                    Tab::Apps => {
                                        self.render_apps(ui, p, &cfg_snap, busy, is_android);
                                    }
                                    Tab::Bootscreen => {
                                        self.render_bootscreen(ui, ctx, p, &checks, &cfg_snap, busy, is_android, active_serial.as_deref(), &boot_path_trimmed, &bios_path_now);
                                    }
                                    Tab::Tweaks => {
                                        self.render_tweaks(ui, p, busy, is_android, active_serial.as_deref());
                                    }
                                    Tab::Backup => {
                                        self.render_backup(ui, p, &cfg_snap, &backups, busy, active_dev.as_ref(), is_android);
                                    }
                                    Tab::Settings => {
                                        self.render_settings(ui, p, &checks, busy);
                                    }
                                }
                            },
                        );

                        // RIGHT HARDWARE HERO COLUMN (explicit top_down layout!)
                        if show_right_col {
                            ui.add_space(col_gap);
                            ui.allocate_ui_with_layout(
                                Vec2::new(right_w, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(right_w);
                                    self.render_hardware_column(ui, p, &devices, active_dev.as_ref(), &cfg_snap, busy, is_android, has_dev);
                                },
                            );
                        }
                    });
                });
            });
    }
}

impl PodToolApp {
    fn render_hardware_column(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        devices: &[backend::PodDevice],
        active_dev: Option<&backend::PodDevice>,
        cfg_snap: &backend::AppConfig,
        busy: bool,
        is_android: bool,
        has_dev: bool,
    ) {
        // 1. DARK OBSIDIAN HARDWARE HERO CARD
        let inner_w = 220.0;
        egui::Frame::none()
            .fill(p.hero_bg)
            .stroke(Stroke::new(1.0_f32, p.hero_border))
            .rounding(Rounding::same(18.0))
            .inner_margin(Margin::same(16.0))
            .show(ui, |ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.vertical_centered(|ui| {
                    let (dot_col, badge_txt, badge_bg, badge_fg) = match active_dev {
                        Some(d) => match d.mode {
                            DeviceMode::Android => (Color32::from_rgb(76, 214, 146), "SP8096 • Connected", Color32::from_rgb(27, 46, 37), Color32::from_rgb(132, 232, 180)),
                            DeviceMode::Fastboot => (Color32::from_rgb(240, 178, 72), "SP8096 • Fastboot", Color32::from_rgb(56, 44, 22), Color32::from_rgb(244, 194, 96)),
                            DeviceMode::Recovery => (Color32::from_rgb(98, 174, 240), "SP8096 • Recovery", Color32::from_rgb(26, 44, 62), Color32::from_rgb(132, 196, 248)),
                            DeviceMode::Unauthorized => (Color32::from_rgb(232, 102, 102), "SP8096 • Unauth", Color32::from_rgb(60, 28, 28), Color32::from_rgb(244, 138, 138)),
                        },
                        None => (p.hero_muted, "Waiting for Pod", Color32::from_rgb(32, 38, 36), p.hero_muted),
                    };
                    dot_pill(ui, dot_col, badge_txt, badge_bg, badge_fg);
                    ui.add_space(6.0);

                    if let Some(ref tex) = self.pod_hero_tex {
                        ui.add(
                            egui::Image::new((tex.id(), Vec2::new(inner_w, 124.0)))
                                .rounding(Rounding::same(10.0)),
                        );
                    }
                    ui.add_space(8.0);

                    if let Some(d) = active_dev {
                        let os_lbl = if d.mode == DeviceMode::Fastboot {
                            "Fastboot Mode".to_string()
                        } else if !d.android_ver.is_empty() {
                            format!("Android {}", d.android_ver)
                        } else {
                            "SP8096".to_string()
                        };
                        ui.label(
                            RichText::new(format!("{} • {}", d.serial, os_lbl))
                                .size(14.0)
                                .strong()
                                .color(p.hero_text),
                        );
                        let sub = if !d.wifi_ip.is_empty() && !d.storage.is_empty() {
                            format!("{} • {}", d.wifi_ip, d.storage)
                        } else if !d.wifi_ip.is_empty() {
                            d.wifi_ip.clone()
                        } else if d.mode == DeviceMode::Fastboot {
                            format!("Product: {}", d.product)
                        } else {
                            "USB-C Connected".into()
                        };
                        ui.label(RichText::new(sub).size(11.5).color(p.hero_muted));
                        ui.add_space(8.0);

                        if cfg_snap.advanced_mode && d.mode == DeviceMode::Android {
                            ui.label(
                                RichText::new(format!(
                                    "CEC: {}  |  Hotplug: {}  |  {}",
                                    if d.cec_on { "ON" } else { "OFF" },
                                    if d.hotplug_on { "ON" } else { "OFF" },
                                    if d.kernel.is_empty() { "4.4" } else { &d.kernel }
                                ))
                                .size(10.5)
                                .color(p.hero_muted),
                            );
                            ui.add_space(8.0);
                        }

                        if devices.len() > 1 {
                            egui::ComboBox::from_id_salt("hero_pod_select")
                                .width(196.0)
                                .selected_text(format!("Pod: {}", d.serial))
                                .show_ui(ui, |ui| {
                                    for dev in devices {
                                        ui.selectable_value(&mut self.selected_serial, dev.serial.clone(), &dev.serial);
                                    }
                                });
                            ui.add_space(6.0);
                        }

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let half = (inner_w - 8.0) / 2.0;
                            if ui
                                .add_enabled(
                                    !busy && is_android,
                                    egui::Button::new(RichText::new("Fastboot").size(11.5).color(p.hero_text))
                                        .fill(Color32::from_rgb(35, 43, 40))
                                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 68, 63)))
                                        .rounding(Rounding::same(8.0))
                                        .min_size(Vec2::new(half, 28.0)),
                                )
                                .clicked()
                            {
                                spawn_quick_action(Arc::clone(&self.state), d.serial.clone(), "reboot_fastboot");
                            }
                            if ui
                                .add_enabled(
                                    !busy && has_dev,
                                    egui::Button::new(RichText::new("Reboot").size(11.5).color(p.hero_text))
                                        .fill(Color32::from_rgb(35, 43, 40))
                                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 68, 63)))
                                        .rounding(Rounding::same(8.0))
                                        .min_size(Vec2::new(half, 28.0)),
                                )
                                .clicked()
                            {
                                spawn_quick_action(Arc::clone(&self.state), d.serial.clone(), "reboot_android");
                            }
                        });
                    } else {
                        ui.label(RichText::new("No Pod Connected").size(14.0).strong().color(p.hero_text));
                        ui.label(
                            RichText::new("Plug into front USB-C or connect over Wi-Fi ADB.")
                                .size(11.5)
                                .color(p.hero_muted),
                        );
                        ui.add_space(8.0);
                        pill(ui, "Auto-detecting every 2s", Color32::from_rgb(32, 39, 36), p.hero_muted);
                    }
                });
            });

        ui.add_space(14.0);

        // 2. ACTIVE BOOTSCREEN CARD
        white_card(p).show(ui, |ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Active Bootscreen").size(13.5).strong().color(p.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match &self.zip_summary_cache.1 {
                        Some(Ok(_)) => pill(ui, "STORE OK", p.sage_soft, p.sage),
                        Some(Err(_)) => pill(ui, "INVALID", p.danger_soft, p.danger),
                        None => pill(ui, "STOCK", p.surface_soft, p.muted),
                    }
                });
            });
            ui.add_space(8.0);

            if let Some(ref tex) = self.bios_preview_tex {
                ui.add(
                    egui::Image::new((tex.id(), Vec2::new(inner_w, 124.0)))
                        .rounding(Rounding::same(10.0)),
                );
            } else {
                egui::Frame::none()
                    .fill(p.surface_soft)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .rounding(Rounding::same(10.0))
                    .show(ui, |ui| {
                        ui.allocate_ui(Vec2::new(inner_w, 108.0), |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.label(RichText::new("No custom bootscreen").size(11.5).color(p.muted));
                            });
                        });
                    });
            }
            ui.add_space(6.0);
            if let Some(Ok(ref sum)) = self.zip_summary_cache.1 {
                ui.label(
                    RichText::new(format!("{}×{} • {} fps • {:.1} MiB", sum.width, sum.height, sum.fps, sum.size_bytes as f64 / (1024.0 * 1024.0)))
                        .size(11.0)
                        .color(p.muted),
                );
            }
            ui.add_space(8.0);
            if soft_btn(ui, true, "Change Boot / BIOS", p, Vec2::new(inner_w, 32.0)) {
                self.tab = Tab::Bootscreen;
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_dashboard(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        checks: &backend::SelfChecks,
        cfg_snap: &backend::AppConfig,
        busy: bool,
        active_dev: Option<&backend::PodDevice>,
        has_dev: bool,
        is_android: bool,
    ) {
        let pt_ok = checks.adb_path.is_some() && checks.fastboot_path.is_some();
        let img_ok = checks.images_found == 3;
        let ff_ok = checks.ffmpeg_path.is_some();

        // ROW 1: 3 Pastel-tinted Readiness Bento Tiles (Concept 1!)
        let gap = 12.0;
        let tile_w = ((ui.available_width() - gap * 2.0) / 3.0).max(120.0);
        ui.horizontal(|ui| {
            // Mint: Platform Tools
            egui::Frame::none()
                .fill(p.sage_soft)
                .stroke(Stroke::new(1.0_f32, p.sage_border))
                .rounding(Rounding::same(16.0))
                .inner_margin(Margin::same(14.0))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(tile_w - 28.0);
                        ui.set_max_width(tile_w - 28.0);
                        ui.label(RichText::new("Platform Tools").size(12.0).strong().color(p.sage));
                        ui.add_space(4.0);
                        ui.label(RichText::new(if pt_ok { "Ready" } else { "Missing" }).size(22.0).strong().color(p.text));
                        if pt_ok {
                            ui.label(RichText::new("adb & fastboot").size(11.5).color(p.muted));
                        } else if primary_btn(ui, !busy, "Download Tools", p.sage, Color32::WHITE, Vec2::new(112.0, 24.0)) {
                            spawn_download_platform_tools(Arc::clone(&self.state));
                        }
                    });
                });

            ui.add_space(gap);

            // Sky: OS Images
            egui::Frame::none()
                .fill(p.sky_soft)
                .stroke(Stroke::new(1.0_f32, p.sky_border))
                .rounding(Rounding::same(16.0))
                .inner_margin(Margin::same(14.0))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(tile_w - 28.0);
                        ui.set_max_width(tile_w - 28.0);
                        ui.label(RichText::new("OS Images").size(12.0).strong().color(p.sky));
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("{} / 3", checks.images_found)).size(22.0).strong().color(p.text));
                        ui.label(RichText::new(if img_ok { "Android 15 TV verified" } else { "Set folder in Settings" }).size(11.5).color(p.muted));
                    });
                });

            ui.add_space(gap);

            // Amber: Video Engine
            egui::Frame::none()
                .fill(p.amber_soft)
                .stroke(Stroke::new(1.0_f32, p.amber_border))
                .rounding(Rounding::same(16.0))
                .inner_margin(Margin::same(14.0))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(tile_w - 28.0);
                        ui.set_max_width(tile_w - 28.0);
                        ui.label(RichText::new("Video Engine").size(12.0).strong().color(p.amber));
                        ui.add_space(4.0);
                        ui.label(RichText::new(if ff_ok { "ffmpeg" } else { "Optional" }).size(22.0).strong().color(p.text));
                        ui.label(RichText::new(if ff_ok { "Steam Deck Repo ready" } else { "Needed for .webm convert" }).size(11.5).color(p.muted));
                    });
                });
        });

        ui.add_space(14.0);

        // ROW 2: Install & Upgrade Card (Adapts cleanly for Android / Linux / Win WIP)
        let card_inner_w = (ui.available_width() - 32.0).max(300.0);
        white_card(p).show(ui, |ui| {
            ui.set_min_width(card_inner_w);
            ui.set_max_width(card_inner_w);
            if matches!(self.os_target, OsTarget::LinuxDesktop | OsTarget::LinuxServer) {
                let flavor = if self.os_target == OsTarget::LinuxDesktop {
                    LinuxFlavor::Desktop
                } else {
                    LinuxFlavor::Server
                };
                let img_dir = PathBuf::from(&cfg_snap.images_dir);
                let has_boot = img_dir.join("pod-linux612-boot-signed.img").is_file();
                let has_rootfs = img_dir.join(flavor.rootfs_filename()).is_file();

                ui.label(RichText::new(format!("{} — Mainline Linux 6.12 LTS", flavor.label())).size(15.5).strong().color(p.text));
                ui.add_space(4.0);
                ui.label(RichText::new("Never touches persist, modem, or bt_firmware. Always reversible back to Android 15 TV.").size(12.0).color(p.muted));
                ui.add_space(12.0);
                let half_w = ((ui.available_width() - 12.0) / 2.0).max(160.0);
                ui.horizontal(|ui| {
                    sub_card(p).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_width(half_w - 24.0);
                            ui.set_max_width(half_w - 24.0);
                            ui.label(RichText::new("RAM-Boot Test (Safe)").size(13.5).strong().color(p.text));
                            ui.label(RichText::new("Boots Linux straight into RAM without modifying eMMC storage.").size(11.5).color(p.muted));
                            ui.add_space(10.0);
                            if primary_btn(ui, !busy && has_dev && has_boot, "Run RAM-Boot Test", p.sky, Color32::WHITE, Vec2::new(half_w - 24.0, 34.0)) {
                                if let Some(d) = active_dev {
                                    spawn_linux_action(Arc::clone(&self.state), d.serial.clone(), d.mode.clone(), flavor, true);
                                }
                            }
                        });
                    });
                    ui.add_space(12.0);
                    sub_card(p).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_width(half_w - 24.0);
                            ui.set_max_width(half_w - 24.0);
                            ui.label(RichText::new("Install Persistent Linux").size(13.5).strong().color(p.text));
                            ui.label(RichText::new(format!("Flashes boot + {}.", flavor.rootfs_filename())).size(11.5).color(p.muted));
                            ui.add_space(10.0);
                            if primary_btn(ui, !busy && has_dev && has_boot && has_rootfs, "Flash Linux to eMMC", p.sage, Color32::WHITE, Vec2::new(half_w - 24.0, 34.0)) {
                                if let Some(d) = active_dev {
                                    spawn_linux_action(Arc::clone(&self.state), d.serial.clone(), d.mode.clone(), flavor, false);
                                }
                            }
                        });
                    });
                });
                return;
            }

            if self.os_target == OsTarget::WindowsArm64Wip {
                ui.label(RichText::new("Windows ARM64 (Work in Progress)").size(15.5).strong().color(p.text));
                ui.add_space(6.0);
                ui.label(RichText::new("APQ8096 UEFI boot chain and driver research is still in progress and not ready for flashing yet.").size(12.0).color(p.muted));
                return;
            }

            ui.horizontal(|ui| {
                ui.label(RichText::new("Install & Upgrade").size(15.5).strong().color(p.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut self.install_apps_on_flash, RichText::new("Install cached APKs").size(11.5).color(p.muted));
                });
            });
            ui.add_space(10.0);

            let half_w = ((card_inner_w - 12.0) / 2.0).max(160.0);
            ui.horizontal_top(|ui| {
                // Clean Install
                sub_card(p).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(half_w - 24.0);
                        ui.set_max_width(half_w - 24.0);
                        ui.set_min_height(104.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Clean Install").size(13.5).strong().color(p.text));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                pill(ui, "Stock Pods", p.surface, p.muted);
                            });
                        });
                        ui.add_space(4.0);
                        ui.label(RichText::new("Wipe storage and flash fresh Android 15 TV firmware. Factory MACs preserved.").size(11.5).color(p.muted));
                        ui.add_space(10.0);
                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                            if primary_btn(ui, !busy && has_dev, "Start Clean Install", p.sage, Color32::WHITE, Vec2::new(half_w - 24.0, 34.0)) {
                                if let Some(d) = active_dev {
                                    spawn_install_or_upgrade(Arc::clone(&self.state), d.serial.clone(), d.mode.clone(), true, self.install_apps_on_flash, false);
                                }
                            }
                        });
                    });
                });

                ui.add_space(12.0);

                // Upgrade OS (Keep Data)
                sub_card(p).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(half_w - 24.0);
                        ui.set_max_width(half_w - 24.0);
                        ui.set_min_height(104.0);
                        ui.label(RichText::new("Upgrade OS (Keep Data)").size(13.5).strong().color(p.text));
                        ui.add_space(4.0);
                        ui.label(RichText::new("Update system files while keeping user apps, logins, and launcher settings.").size(11.5).color(p.muted));
                        ui.add_space(10.0);
                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                            if primary_btn(ui, !busy && has_dev, "Upgrade OS", p.sky_soft, p.sky, Vec2::new(half_w - 24.0, 34.0)) {
                                if let Some(d) = active_dev {
                                    spawn_install_or_upgrade(Arc::clone(&self.state), d.serial.clone(), d.mode.clone(), false, false, false);
                                }
                            }
                        });
                    });
                });
            });
        });

        ui.add_space(14.0);

        // ROW 3: Quick Actions & Boot Progress 4-Stage Track (Concept 1!)
        let progress = self.state.lock().unwrap().job_progress;
        let status = self.state.lock().unwrap().job_status.clone();
        white_card(p).show(ui, |ui| {
            ui.set_min_width(card_inner_w);
            ui.set_max_width(card_inner_w);
            ui.label(RichText::new("Quick Actions & Boot Progress").size(14.5).strong().color(p.text));
            ui.add_space(8.0);
            draw_stage_track(ui, p, progress, &status);

            if cfg_snap.advanced_mode {
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Wireless ADB:").size(12.0).color(p.muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.wifi_ip_input)
                            .hint_text("192.168.x.x:5555")
                            .desired_width(155.0),
                    );
                    let has_ip = !self.wifi_ip_input.trim().is_empty();
                    if soft_btn(ui, !busy && has_ip, "Connect", p, Vec2::new(72.0, 28.0)) {
                        let ip = self.wifi_ip_input.trim().to_string();
                        {
                            let mut s = self.state.lock().unwrap();
                            s.config.last_wifi_adb_ip = ip.clone();
                            save_config(&s.config);
                        }
                        spawn_wifi_adb_connect(Arc::clone(&self.state), ip, false);
                    }
                    if soft_btn(ui, !busy && has_ip, "Disconnect", p, Vec2::new(82.0, 28.0)) {
                        spawn_wifi_adb_connect(Arc::clone(&self.state), self.wifi_ip_input.trim().to_string(), true);
                    }
                    if soft_btn(ui, !busy && is_android, "Provision Only", p, Vec2::new(105.0, 28.0)) {
                        if let Some(d) = active_dev {
                            spawn_install_or_upgrade(Arc::clone(&self.state), d.serial.clone(), d.mode.clone(), false, self.install_apps_on_flash, true);
                        }
                    }
                    if soft_btn(ui, !busy && is_android, "Optimize (ART AOT)", p, Vec2::new(128.0, 28.0)) {
                        if let Some(d) = active_dev {
                            spawn_aot_optimize(Arc::clone(&self.state), d.serial.clone());
                        }
                    }
                });
            }
        });
    }

    fn render_apps(&mut self, ui: &mut egui::Ui, p: Palette, cfg_snap: &backend::AppConfig, busy: bool, is_android: bool) {
        if matches!(self.os_target, OsTarget::LinuxDesktop | OsTarget::LinuxServer) {
            white_card(p).show(ui, |ui| {
                ui.label(RichText::new("Linux Software & Docker Stacks (Debian 12 ARM64)").size(15.5).strong().color(p.text));
                ui.label(RichText::new("Deploy curated APT packages and Docker Compose stacks over SSH.").size(12.0).color(p.muted));
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label("Host/IP:");
                    ui.add(egui::TextEdit::singleline(&mut self.linux_ssh_host).desired_width(175.0));
                    ui.label("User:");
                    ui.add(egui::TextEdit::singleline(&mut self.linux_ssh_user).desired_width(60.0));
                    ui.label("Pass:");
                    ui.add(egui::TextEdit::singleline(&mut self.linux_ssh_pass).password(true).desired_width(70.0));
                    if soft_btn(ui, !busy && !self.linux_ssh_host.trim().is_empty(), "Test SSH", p, Vec2::new(80.0, 28.0)) {
                        spawn_linux_ssh_test(Arc::clone(&self.state), self.linux_ssh_host.clone(), self.linux_ssh_user.clone(), self.linux_ssh_pass.clone());
                    }
                });
                ui.add_space(10.0);
                let items = linux_catalog();
                let mut by_cat: BTreeMap<&str, Vec<_>> = BTreeMap::new();
                for it in &items {
                    by_cat.entry(it.category).or_default().push(it);
                }
                let avail = ui.available_width();
                let cols = if avail >= 1100.0 { 3 } else { 2 };
                let card_gap = 10.0;
                let card_w = ((avail - card_gap * (cols as f32 - 1.0)) / cols as f32).max(210.0);
                for (cname, list) in by_cat {
                    ui.label(RichText::new(cname).size(12.5).strong().color(p.sage));
                    ui.add_space(4.0);
                    for chunk in list.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            for (ci, item) in chunk.iter().enumerate() {
                                if ci > 0 {
                                    ui.add_space(card_gap);
                                }
                                let mut checked = self.selected_linux_ids.contains(item.id);
                                egui::Frame::none()
                                    .fill(if checked { p.sage_soft } else { p.surface_soft })
                                    .stroke(Stroke::new(1.0_f32, if checked { p.sage_border } else { p.border }))
                                    .rounding(Rounding::same(12.0))
                                    .inner_margin(Margin::same(10.0))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.set_min_width(card_w - 20.0);
                                            ui.set_max_width(card_w - 20.0);
                                            ui.horizontal(|ui| {
                                                if ui.checkbox(&mut checked, RichText::new(item.name).strong().size(12.5)).changed() {
                                                    if checked { self.selected_linux_ids.insert(item.id.to_string()); } else { self.selected_linux_ids.remove(item.id); }
                                                }
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    let (badge, bg, fg) = match item.kind {
                                                        LinuxItemKind::DockerStack => ("Docker", p.sky_soft, p.sky),
                                                        LinuxItemKind::ShellScript => ("Upstream", p.amber_soft, p.amber),
                                                        LinuxItemKind::Apt => ("APT", p.sage_soft, p.sage),
                                                    };
                                                    pill(ui, badge, bg, fg);
                                                });
                                            });
                                            ui.label(RichText::new(item.desc).size(11.0).color(p.muted));
                                        });
                                    });
                            }
                        });
                        ui.add_space(6.0);
                    }
                    ui.add_space(6.0);
                }
                let sel_vec: Vec<String> = self.selected_linux_ids.iter().cloned().collect();
                ui.horizontal_wrapped(|ui| {
                    if primary_btn(ui, !busy && !sel_vec.is_empty() && !self.linux_ssh_host.trim().is_empty(), &format!("Install Selected ({}) via SSH", sel_vec.len()), p.sage, Color32::WHITE, Vec2::new(220.0, 34.0)) {
                        spawn_linux_software_job(Arc::clone(&self.state), self.linux_ssh_host.clone(), self.linux_ssh_user.clone(), self.linux_ssh_pass.clone(), sel_vec.clone());
                    }
                    if soft_btn(ui, !sel_vec.is_empty(), "Copy Provision Script", p, Vec2::new(165.0, 34.0)) {
                        ui.ctx().copy_text(build_linux_provision_script(&sel_vec));
                        self.state.lock().unwrap().push_log(LogLevel::Ok, "Copied Linux provisioning script to clipboard.");
                    }
                });
            });
            return;
        }

        white_card(p).show(ui, |ui| {
            let all = catalog();
            let apks_dir = PathBuf::from(&cfg_snap.apks_dir);
            let q = self.top_search.trim().to_ascii_lowercase();

            ui.horizontal(|ui| {
                ui.label(RichText::new("Apps & Stacks (34 Vetted TV Apps)").size(15.5).strong().color(p.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_btn(ui, !busy && is_android, &format!("Install ({})", self.selected_app_ids.len()), p.sage, Color32::WHITE, Vec2::new(112.0, 30.0)) {
                        spawn_app_job(Arc::clone(&self.state), self.selected_app_ids.iter().cloned().collect(), self.force_redownload, Some(self.selected_serial.clone()));
                    }
                    if soft_btn(ui, !busy, "Download Selected", p, Vec2::new(136.0, 30.0)) {
                        spawn_app_job(Arc::clone(&self.state), self.selected_app_ids.iter().cloned().collect(), self.force_redownload, None);
                    }
                });
            });
            ui.add_space(8.0);

            // Category filter pills
            let mut cats: Vec<&str> = vec!["All"];
            for a in &all {
                if !cats.contains(&a.category) {
                    cats.push(a.category);
                }
            }
            ui.horizontal_wrapped(|ui| {
                for c in cats {
                    let active = self.app_cat_filter == c;
                    if ui
                        .add(
                            egui::Button::new(RichText::new(c).size(11.5).strong().color(if active { Color32::WHITE } else { p.text }))
                                .fill(if active { p.sage } else { p.surface_soft })
                                .stroke(Stroke::new(1.0_f32, if active { p.sage } else { p.border }))
                                .rounding(Rounding::same(99.0))
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .clicked()
                    {
                        self.app_cat_filter = c.to_string();
                    }
                }
                if soft_btn(ui, true, "Vanilla (2)", p, Vec2::new(82.0, 24.0)) {
                    self.selected_app_ids.clear();
                    for a in &all { if a.vanilla_default { self.selected_app_ids.insert(a.id.to_string()); } }
                }
                if soft_btn(ui, true, "Clear", p, Vec2::new(56.0, 24.0)) {
                    self.selected_app_ids.clear();
                }
                ui.checkbox(&mut self.force_redownload, RichText::new("Force latest").size(11.5).color(p.muted));
            });

            ui.add_space(10.0);

            let filtered: Vec<_> = all
                .iter()
                .filter(|a| self.app_cat_filter == "All" || a.category == self.app_cat_filter)
                .filter(|a| {
                    q.is_empty()
                        || a.name.to_ascii_lowercase().contains(&q)
                        || a.desc.to_ascii_lowercase().contains(&q)
                        || a.category.to_ascii_lowercase().contains(&q)
                })
                .collect();

            let avail = ui.available_width();
            let cols = if avail >= 1100.0 { 3 } else { 2 };
            let card_gap = 10.0;
            let card_w = ((avail - card_gap * (cols as f32 - 1.0)) / cols as f32).max(210.0);
            for chunk in filtered.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (ci, app) in chunk.iter().enumerate() {
                        if ci > 0 {
                            ui.add_space(card_gap);
                        }
                        let fpath = apks_dir.join(app.filename);
                        let cached_sz = fs::metadata(&fpath).ok().filter(|m| m.len() > 100_000).map(|m| m.len() as f32 / 1_048_576.0);
                        let mut checked = self.selected_app_ids.contains(app.id);
                        egui::Frame::none()
                            .fill(if checked { p.sage_soft } else { p.surface_soft })
                            .stroke(Stroke::new(1.0_f32, if checked { p.sage_border } else { p.border }))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(Margin::same(10.0))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_min_width(card_w - 20.0);
                                    ui.set_max_width(card_w - 20.0);
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut checked, RichText::new(app.name).strong().size(12.5)).changed() {
                                            if checked { self.selected_app_ids.insert(app.id.to_string()); } else { self.selected_app_ids.remove(app.id); }
                                        }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if let Some(mb) = cached_sz {
                                                pill(ui, &format!("{:.1} MB", mb), p.sage_soft, p.sage);
                                            } else {
                                                pill(ui, "Upstream", p.surface, p.muted);
                                            }
                                        });
                                    });
                                    ui.label(RichText::new(app.desc).size(11.0).color(p.muted));
                                });
                            });
                    }
                });
                ui.add_space(6.0);
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_bootscreen(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: Palette,
        checks: &backend::SelfChecks,
        cfg_snap: &backend::AppConfig,
        busy: bool,
        is_android: bool,
        active_serial: Option<&str>,
        boot_path_trimmed: &str,
        bios_path_now: &str,
    ) {
        if !self.sdr_loaded_once {
            self.sdr_loaded_once = true;
            spawn_fetch_sdr_posts(
                Arc::clone(&self.state),
                self.sdr_page,
                self.sdr_sort.clone(),
                self.sdr_search.clone(),
            );
        }

        // Sync newly downloaded thumbnails
        let thumbs_to_decode: Vec<(String, Vec<u8>)> = {
            let s = self.state.lock().unwrap();
            s.sdr_thumbs
                .iter()
                .filter(|(id, _)| !self.sdr_textures.contains_key(*id))
                .map(|(id, bytes)| (id.clone(), bytes.clone()))
                .collect()
        };
        for (id, bytes) in thumbs_to_decode {
            if let Some(tex) = load_texture_from_bytes(ctx, &format!("sdr_thumb_{}", id), &bytes) {
                self.sdr_textures.insert(id, tex);
            }
        }

        // Segmented sub-tabs header card (matches exact width of 2-col gallery below)
        let header_inner_w = (ui.available_width() - 32.0).max(260.0);
        white_card(p).show(ui, |ui| {
            ui.set_min_width(header_inner_w);
            ui.set_max_width(header_inner_w);
            ui.horizontal_wrapped(|ui| {
                for (sub, lbl) in [
                    (BootSubTab::Repo, "Steam Deck Repo"),
                    (BootSubTab::Local, "Local File / URL"),
                    (BootSubTab::Bios, "BIOS Splash (SPLASH!!)"),
                ] {
                    let active = self.boot_sub == sub;
                    if ui
                        .add(
                            egui::Button::new(RichText::new(lbl).size(12.0).strong().color(if active { Color32::WHITE } else { p.text }))
                                .fill(if active { p.sage } else { p.surface_soft })
                                .stroke(Stroke::NONE)
                                .rounding(Rounding::same(99.0))
                                .min_size(Vec2::new(0.0, 28.0)),
                        )
                        .clicked()
                    {
                        self.boot_sub = sub;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if checks.ffmpeg_path.is_some() {
                        pill(ui, "ffmpeg OK", p.sage_soft, p.sage);
                    } else {
                        pill(ui, "ffmpeg missing", p.amber_soft, p.amber);
                    }
                });
            });

            if cfg_snap.advanced_mode {
                ui.add_space(10.0);
                let mut s = self.state.lock().unwrap();
                let mut changed = false;
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("boot_res_c1")
                        .selected_text(s.config.boot_convert_opts.resolution.label())
                        .width(175.0)
                        .show_ui(ui, |ui| {
                            changed |= ui.selectable_value(&mut s.config.boot_convert_opts.resolution, BootResolution::Hd720, BootResolution::Hd720.label()).changed();
                            changed |= ui.selectable_value(&mut s.config.boot_convert_opts.resolution, BootResolution::Fhd1080, BootResolution::Fhd1080.label()).changed();
                        });
                    egui::ComboBox::from_id_salt("boot_scale_c1")
                        .selected_text(s.config.boot_convert_opts.scale_mode.label())
                        .width(160.0)
                        .show_ui(ui, |ui| {
                            changed |= ui.selectable_value(&mut s.config.boot_convert_opts.scale_mode, ScaleMode::FitLetterbox, ScaleMode::FitLetterbox.label()).changed();
                            changed |= ui.selectable_value(&mut s.config.boot_convert_opts.scale_mode, ScaleMode::FillCrop, ScaleMode::FillCrop.label()).changed();
                        });
                    egui::ComboBox::from_id_salt("boot_loop_c1")
                        .selected_text(s.config.boot_convert_opts.loop_mode.label())
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            changed |= ui.selectable_value(&mut s.config.boot_convert_opts.loop_mode, BootLoopMode::PlayOnceHoldLast, BootLoopMode::PlayOnceHoldLast.label()).changed();
                            changed |= ui.selectable_value(&mut s.config.boot_convert_opts.loop_mode, BootLoopMode::LoopContinuous, BootLoopMode::LoopContinuous.label()).changed();
                        });
                    egui::ComboBox::from_id_salt("boot_fps_c1")
                        .selected_text(format!("{} fps", s.config.boot_convert_opts.fps))
                        .width(68.0)
                        .show_ui(ui, |ui| {
                            for f in [15u32, 24, 30] {
                                changed |= ui.selectable_value(&mut s.config.boot_convert_opts.fps, f, format!("{} fps", f)).changed();
                            }
                        });
                });
                if changed {
                    save_config(&s.config);
                }
            }
        });

        ui.add_space(12.0);

        match self.boot_sub {
            BootSubTab::Repo => {
                let (sdr_posts, sdr_loading, sdr_error) = {
                    let s = self.state.lock().unwrap();
                    (s.sdr_posts.clone(), s.sdr_loading, s.sdr_error.clone())
                };
                let mut trigger_fetch = false;
                ui.horizontal_wrapped(|ui| {
                    let sort_label = match self.sdr_sort.as_str() {
                        "likes-desc" => "Most Liked",
                        "downloads-desc" => "Most Downloaded",
                        "created_at-desc" => "Newest",
                        "created_at-asc" => "Oldest",
                        _ => "Trending",
                    };
                    egui::ComboBox::from_id_salt("sdr_sort_c1")
                        .selected_text(sort_label)
                        .width(138.0)
                        .show_ui(ui, |ui| {
                            for (k, lbl) in [
                                ("trending", "Trending"),
                                ("likes-desc", "Most Liked"),
                                ("downloads-desc", "Most Downloaded"),
                                ("created_at-desc", "Newest"),
                                ("created_at-asc", "Oldest"),
                            ] {
                                if ui.selectable_label(self.sdr_sort == k, lbl).clicked() {
                                    self.sdr_sort = k.to_string();
                                    self.sdr_page = 1;
                                    self.sdr_search = self.top_search.clone();
                                    trigger_fetch = true;
                                }
                            }
                        });
                    if soft_btn(ui, !sdr_loading, "Refresh", p, Vec2::new(72.0, 28.0)) {
                        self.sdr_search = self.top_search.clone();
                        self.sdr_page = 1;
                        trigger_fetch = true;
                    }
                    if !self.sdr_search.trim().is_empty() {
                        pill(ui, &format!("Filter: {}", truncate_chars(self.sdr_search.trim(), 22)), p.sage_soft, p.sage);
                        if soft_btn(ui, !sdr_loading, "Clear", p, Vec2::new(56.0, 24.0)) {
                            self.top_search.clear();
                            self.sdr_search.clear();
                            self.sdr_page = 1;
                            trigger_fetch = true;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if soft_btn(ui, !sdr_loading && !sdr_posts.is_empty(), "Next >", p, Vec2::new(62.0, 28.0)) {
                            self.sdr_page += 1;
                            trigger_fetch = true;
                        }
                        ui.add_space(6.0);
                        ui.label(RichText::new(format!("Page {}", self.sdr_page)).size(12.0).color(p.muted));
                        ui.add_space(6.0);
                        if soft_btn(ui, !sdr_loading && self.sdr_page > 1, "< Prev", p, Vec2::new(62.0, 28.0)) {
                            self.sdr_page = self.sdr_page.saturating_sub(1).max(1);
                            trigger_fetch = true;
                        }
                    });
                });
                if trigger_fetch {
                    spawn_fetch_sdr_posts(Arc::clone(&self.state), self.sdr_page, self.sdr_sort.clone(), self.sdr_search.clone());
                }
                if let Some(err) = sdr_error {
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("Steam Deck Repo error: {}", err)).color(p.danger).size(12.0));
                }

                ui.add_space(10.0);
                let opts_now = cfg_snap.boot_convert_opts.clone();
                let avail = ui.available_width();
                let cols = if avail >= 1180.0 {
                    4
                } else if avail >= 840.0 {
                    3
                } else {
                    2
                };
                let card_gap = 12.0;
                let card_w = ((avail - card_gap * (cols as f32 - 1.0)) / cols as f32).max(200.0);
                for chunk in sdr_posts.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for (ci, post) in chunk.iter().enumerate() {
                            if ci > 0 {
                                ui.add_space(card_gap);
                            }
                            white_card(p).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_min_width(card_w - 20.0);
                                    ui.set_max_width(card_w - 20.0);
                                    let img_w = card_w - 22.0;
                                    // True 16:9 height with no squashing cap!
                                    let img_h = (img_w * 0.5625).round();
                                    if let Some(tex) = self.sdr_textures.get(&post.id) {
                                        let (rect, _) = ui.allocate_exact_size(Vec2::new(img_w, img_h), Sense::hover());
                                        ui.painter().rect_filled(rect, Rounding::same(10.0), p.surface_soft);
                                        let tex_sz = tex.size_vec2();
                                        let src_aspect = if tex_sz.y > 0.0 { tex_sz.x / tex_sz.y } else { 16.0 / 9.0 };
                                        let dst_aspect = img_w / img_h;
                                        let uv = if src_aspect > dst_aspect {
                                            let half = (dst_aspect / src_aspect) * 0.5;
                                            egui::Rect::from_min_max(egui::pos2(0.5 - half, 0.0), egui::pos2(0.5 + half, 1.0))
                                        } else {
                                            let half = (src_aspect / dst_aspect) * 0.5;
                                            egui::Rect::from_min_max(egui::pos2(0.0, 0.5 - half), egui::pos2(1.0, 0.5 + half))
                                        };
                                        ui.painter().image(tex.id(), rect, uv, Color32::WHITE);
                                    } else {
                                        egui::Frame::none().fill(p.surface_soft).rounding(Rounding::same(10.0)).show(ui, |ui| {
                                            ui.allocate_ui(Vec2::new(img_w, img_h), |ui| {
                                                ui.centered_and_justified(|ui| {
                                                    ui.label(RichText::new("Preview").size(11.0).color(p.muted));
                                                });
                                            });
                                        });
                                    }
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(truncate_chars(&post.title, 30)).strong().size(12.5).color(p.text));
                                    let author = if post.author.is_empty() { "Community" } else { &post.author };
                                    ui.label(
                                        RichText::new(format!("{} • {}s • {} likes", author, post.video_duration, post.likes))
                                            .size(11.0)
                                            .color(p.muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let bw = (img_w - 6.0) / 2.0;
                                        if soft_btn(ui, !busy, "Download", p, Vec2::new(bw, 28.0)) {
                                            spawn_import_steamdeckrepo(Arc::clone(&self.state), post.video.clone(), Some(post.slug.clone()), opts_now.clone(), None);
                                        }
                                        if primary_btn(ui, !busy && is_android, "Install (ADB)", p.sage, Color32::WHITE, Vec2::new(bw, 28.0)) {
                                            spawn_import_steamdeckrepo(Arc::clone(&self.state), post.video.clone(), Some(post.slug.clone()), opts_now.clone(), active_serial.map(|s| s.to_string()));
                                        }
                                    });
                                });
                            });
                        }
                    });
                    ui.add_space(10.0);
                }
            }
            BootSubTab::Local => {
                white_card(p).show(ui, |ui| {
                    ui.label(RichText::new("Import Steam Deck Repo URL or Local Video / ZIP").size(14.5).strong().color(p.text));
                    ui.add_space(8.0);
                    let opts_now = cfg_snap.boot_convert_opts.clone();
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.sdr_url_input)
                                .hint_text("https://steamdeckrepo.com/post/... or direct .webm URL")
                                .desired_width((ui.available_width() - 250.0).max(160.0)),
                        );
                        let has_url = !self.sdr_url_input.trim().is_empty();
                        if soft_btn(ui, !busy && has_url, "Download", p, Vec2::new(86.0, 28.0)) {
                            spawn_import_steamdeckrepo(Arc::clone(&self.state), self.sdr_url_input.trim().to_string(), None, opts_now.clone(), None);
                        }
                        if primary_btn(ui, !busy && has_url && is_android, "Download & Install", p.sage, Color32::WHITE, Vec2::new(138.0, 28.0)) {
                            spawn_import_steamdeckrepo(Arc::clone(&self.state), self.sdr_url_input.trim().to_string(), None, opts_now.clone(), active_serial.map(|s| s.to_string()));
                        }
                    });

                    ui.add_space(10.0);
                    let mut pending_convert: Option<PathBuf> = None;
                    {
                        let mut s = self.state.lock().unwrap();
                        let mut changed = false;
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut s.config.bootanimation_path)
                                    .hint_text("Active bootanimation.zip path...")
                                    .desired_width((ui.available_width() - 180.0).max(160.0)),
                            );
                            if soft_btn(ui, !busy, "Browse Video / ZIP", p, Vec2::new(138.0, 28.0)) {
                                if let Some(file) = rfd::FileDialog::new()
                                    .add_filter("Video or Boot Animation", &["webm", "mp4", "gif", "mkv", "mov", "zip"])
                                    .pick_file()
                                {
                                    if is_video_extension(&file) {
                                        pending_convert = Some(file);
                                    } else {
                                        s.config.bootanimation_path = file.to_string_lossy().to_string();
                                        s.config.opt_custom_bootscreen = true;
                                        changed = true;
                                    }
                                }
                            }
                        });
                        changed |= ui.checkbox(&mut s.config.opt_custom_bootscreen, "Auto-apply during Clean Install / Upgrade").changed();
                        if changed {
                            save_config(&s.config);
                        }
                    }
                    if let Some(vid) = pending_convert {
                        spawn_convert_bootscreen(Arc::clone(&self.state), vid, opts_now, None);
                    }

                    ui.add_space(10.0);
                    let has_valid_zip = matches!(&self.zip_summary_cache.1, Some(Ok(_)));
                    ui.horizontal(|ui| {
                        if primary_btn(ui, !busy && is_android && has_valid_zip, "Install Active ZIP (ADB)", p.sage, Color32::WHITE, Vec2::new(180.0, 32.0)) {
                            if let Some(ser) = active_serial {
                                spawn_install_bootanimation(Arc::clone(&self.state), ser.to_string(), PathBuf::from(boot_path_trimmed));
                            }
                        }
                        if soft_btn(ui, !busy && is_android, "Restore Stock Bootscreen", p, Vec2::new(180.0, 32.0)) {
                            if let Some(ser) = active_serial {
                                spawn_restore_bootanimation(Arc::clone(&self.state), ser.to_string());
                            }
                        }
                    });
                });
            }
            BootSubTab::Bios => {
                white_card(p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("BIOS / Bootloader Splash (Qualcomm SPLASH!! RLE24)").size(14.5).strong().color(p.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            pill(ui, "mmcblk0p31 Verified", p.sage_soft, p.sage);
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new("Verified on SP8096: 32.6 MiB splash partition using 512-byte SPLASH!! header + RLE24 BGR888. Auto-backs up your stock splash partition once before writing.").size(12.0).color(p.muted));
                    ui.add_space(10.0);

                    if let Some(ref tex) = self.bios_preview_tex {
                        ui.add(egui::Image::new((tex.id(), Vec2::new(320.0, 180.0))).rounding(Rounding::same(12.0)));
                    } else {
                        egui::Frame::none().fill(p.surface_soft).rounding(Rounding::same(12.0)).show(ui, |ui| {
                            ui.allocate_ui(Vec2::new(320.0, 180.0), |ui| {
                                ui.centered_and_justified(|ui| {
                                    ui.label(RichText::new("No splash frame selected yet").size(12.0).color(p.muted));
                                });
                            });
                        });
                    }
                    ui.add_space(10.0);
                    if cfg_snap.advanced_mode {
                        let mut s = self.state.lock().unwrap();
                        if ui.add(egui::Slider::new(&mut s.config.boot_convert_opts.bios_frame_pct, 0.0..=1.0).text("Auto-extract frame %")).changed() {
                            save_config(&s.config);
                        }
                        ui.add_space(6.0);
                    }
                    let has_frame = !bios_path_now.is_empty() && PathBuf::from(bios_path_now).is_file();
                    ui.horizontal_wrapped(|ui| {
                        if soft_btn(ui, !busy, "Pick Custom Image / Video Frame", p, Vec2::new(205.0, 32.0)) {
                            if let Some(file) = rfd::FileDialog::new()
                                .add_filter("Image or Video", &["png", "jpg", "jpeg", "webm", "mp4"])
                                .pick_file()
                            {
                                spawn_extract_bios_splash(Arc::clone(&self.state), file, cfg_snap.boot_convert_opts.scale_mode);
                            }
                        }
                        if primary_btn(ui, !busy && is_android && has_frame, "Flash BIOS Splash (ADB Root)", p.sage, Color32::WHITE, Vec2::new(200.0, 32.0)) {
                            if let Some(ser) = active_serial {
                                spawn_flash_bios_splash(Arc::clone(&self.state), ser.to_string(), PathBuf::from(bios_path_now));
                            }
                        }
                        if soft_btn(ui, !busy && is_android, "Restore Stock Splash", p, Vec2::new(160.0, 32.0)) {
                            if let Some(ser) = active_serial {
                                spawn_restore_bios_splash(Arc::clone(&self.state), ser.to_string());
                            }
                        }
                    });
                });
            }
        }
    }

    fn render_tweaks(&mut self, ui: &mut egui::Ui, p: Palette, busy: bool, is_android: bool, active_serial: Option<&str>) {
        white_card(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Device Tweaks & Provisioning").size(15.5).strong().color(p.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill(ui, "Advanced Mode", p.sky_soft, p.sky);
                });
            });
            ui.add_space(10.0);
            let mut s = self.state.lock().unwrap();
            let mut changed = false;
            changed |= ui.checkbox(&mut s.config.opt_skip_setup, "Skip phone setup wizard, lockscreen, and sleep timer").changed();
            changed |= ui.checkbox(&mut s.config.opt_hide_battery, "Hide battery icon (wall-powered device)").changed();
            changed |= ui.checkbox(&mut s.config.opt_lock_landscape, "Lock landscape orientation for TV").changed();
            changed |= ui.checkbox(&mut s.config.opt_hide_status_bar, "Hide phone status bar (immersive.status=*)").changed();
            changed |= ui.checkbox(&mut s.config.opt_autohide_taskbar, "Auto-hide bottom taskbar (transient gesture navigation)").changed();
            changed |= ui.checkbox(&mut s.config.opt_disable_phone_apps, "Disable 12 leftover phone & stock Mersive apps").changed();
            changed |= ui.checkbox(&mut s.config.opt_tv_perf_ui, "Speed up TV animations (0.5x), mute clicks, 15/15 HDMI volume").changed();
            changed |= ui.checkbox(&mut s.config.opt_aot_optimize, "Run ART AOT app optimization (speed-profile) after install").changed();
            changed |= ui.checkbox(&mut s.config.opt_usb_mtp, "Enable USB MTP file transfer alongside ADB (opt-in)").changed();
            changed |= ui.checkbox(&mut s.config.opt_wifi_adb, "Enable Wireless ADB on port 5555 (opt-in)").changed();
            if changed {
                save_config(&s.config);
            }
            drop(s);
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if primary_btn(ui, !busy && is_android, "Apply Tweaks via ADB", p.sage, Color32::WHITE, Vec2::new(175.0, 32.0)) {
                    if let Some(ser) = active_serial {
                        spawn_install_or_upgrade(Arc::clone(&self.state), ser.to_string(), DeviceMode::Android, false, false, true);
                    }
                }
                if soft_btn(ui, !busy && is_android, "Optimize Apps (ART AOT)", p, Vec2::new(180.0, 32.0)) {
                    if let Some(ser) = active_serial {
                        spawn_aot_optimize(Arc::clone(&self.state), ser.to_string());
                    }
                }
            });
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_backup(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        cfg_snap: &backend::AppConfig,
        backups: &[backend::BackupEntry],
        busy: bool,
        active_dev: Option<&backend::PodDevice>,
        is_android: bool,
    ) {
        let half_w = ((ui.available_width() - 14.0) / 2.0).max(240.0);
        ui.horizontal_top(|ui| {
            white_card(p).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(half_w - 32.0);
                    ui.set_max_width(half_w - 32.0);
                    ui.set_min_height(152.0);
                    ui.label(RichText::new("Backup Partitions (ADB Root)").size(14.5).strong().color(p.text));
                    ui.add_space(4.0);
                    ui.label(RichText::new("Saves raw .img files + verified SHA-256 manifest per Pod serial.").size(11.5).color(p.muted));
                    ui.add_space(10.0);
                    if cfg_snap.advanced_mode {
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.bk_boot, "boot");
                            ui.checkbox(&mut self.bk_recovery, "recovery");
                            ui.checkbox(&mut self.bk_splash, "splash");
                            ui.checkbox(&mut self.bk_persist, "persist");
                            ui.checkbox(&mut self.bk_modem, "modem");
                            ui.checkbox(&mut self.bk_bluetooth, "bluetooth");
                            ui.checkbox(&mut self.bk_aboot, "aboot");
                        });
                    } else {
                        ui.label(RichText::new("Easy Mode backs up 6 standard partitions: boot, recovery, splash, persist, modem, bluetooth.").size(11.5).color(p.muted));
                    }
                    ui.add_space(12.0);
                    if primary_btn(ui, !busy && is_android, "Backup Selected Pod", p.sage, Color32::WHITE, Vec2::new(half_w - 32.0, 34.0)) {
                        let mut parts = vec![];
                        if self.bk_boot { parts.push("boot".into()); }
                        if self.bk_recovery { parts.push("recovery".into()); }
                        if self.bk_splash { parts.push("splash".into()); }
                        if self.bk_persist { parts.push("persist".into()); }
                        if self.bk_modem { parts.push("modem".into()); }
                        if self.bk_bluetooth { parts.push("bluetooth".into()); }
                        if self.bk_aboot { parts.push("aboot".into()); }
                        spawn_backup(Arc::clone(&self.state), self.selected_serial.clone(), parts);
                    }
                });
            });

            ui.add_space(14.0);

            white_card(p).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(half_w - 32.0);
                    ui.set_max_width(half_w - 32.0);
                    ui.set_min_height(152.0);
                    ui.label(RichText::new("Restore from Backup (Fastboot)").size(14.5).strong().color(p.text));
                    ui.add_space(4.0);
                    ui.label(RichText::new("Verifies SHA-256 before flashing. Factory partitions stay locked by default.").size(11.5).color(p.muted));
                    ui.add_space(10.0);
                    if backups.is_empty() {
                        ui.label(RichText::new("No backups found yet.").size(12.0).color(p.muted));
                    } else {
                        if self.selected_backup_idx >= backups.len() {
                            self.selected_backup_idx = 0;
                        }
                        egui::ComboBox::from_id_salt("backup_pick_c1")
                            .width(half_w - 40.0)
                            .selected_text(format!("{} ({} files)", backups[self.selected_backup_idx].name, backups[self.selected_backup_idx].file_count))
                            .show_ui(ui, |ui| {
                                for (idx, b) in backups.iter().enumerate() {
                                    ui.selectable_value(&mut self.selected_backup_idx, idx, format!("{} ({} files)", b.name, b.file_count));
                                }
                            });
                        ui.add_space(8.0);
                        if cfg_snap.advanced_mode {
                            ui.checkbox(&mut self.restore_sensitive, RichText::new("Include factory partitions").color(p.danger));
                            if self.restore_sensitive {
                                ui.checkbox(&mut self.confirm_sensitive, RichText::new("Confirm backup matches this Pod").color(p.danger));
                            }
                        } else {
                            self.restore_sensitive = false;
                            self.confirm_sensitive = false;
                        }
                        ui.add_space(10.0);
                        let is_fb = active_dev.map(|d| d.mode == DeviceMode::Fastboot).unwrap_or(false);
                        let allowed = !self.restore_sensitive || self.confirm_sensitive;
                        if primary_btn(ui, !busy && is_fb && allowed, "Restore to Fastboot Pod", p.danger, Color32::WHITE, Vec2::new(half_w - 32.0, 34.0)) {
                            spawn_restore(Arc::clone(&self.state), self.selected_serial.clone(), backups[self.selected_backup_idx].path.clone(), self.restore_sensitive);
                        }
                    }
                });
            });
        });
    }

    fn render_settings(&mut self, ui: &mut egui::Ui, p: Palette, checks: &backend::SelfChecks, busy: bool) {
        white_card(p).show(ui, |ui| {
            ui.label(RichText::new("Paths & Settings").size(15.5).strong().color(p.text));
            ui.add_space(10.0);

            let mut s = self.state.lock().unwrap();
            let mut changed = false;
            let row = |ui: &mut egui::Ui, label: &str, val: &mut String, changed: &mut bool| {
                ui.label(RichText::new(label).size(12.0).strong().color(p.text));
                ui.horizontal(|ui| {
                    if ui.add(egui::TextEdit::singleline(val).desired_width((ui.available_width() - 105.0).max(200.0))).changed() {
                        *changed = true;
                    }
                    if soft_btn(ui, true, "Browse", p, Vec2::new(78.0, 26.0)) {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            *val = folder.to_string_lossy().to_string();
                            *changed = true;
                        }
                    }
                });
                ui.add_space(8.0);
            };
            row(ui, "OS Images Folder (boot, recovery, system.simg)", &mut s.config.images_dir, &mut changed);
            row(ui, "Platform Tools Folder (blank = auto-detect/download)", &mut s.config.platform_tools_dir, &mut changed);
            row(ui, "TV APKs Folder", &mut s.config.apks_dir, &mut changed);
            row(ui, "Backups Folder", &mut s.config.backups_dir, &mut changed);
            row(ui, "Bootscreens Cache Folder", &mut s.config.bootscreens_dir, &mut changed);

            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new("Optional Wi-Fi SSID (auto-connect after install)").size(12.0).strong());
            if ui.add(egui::TextEdit::singleline(&mut s.config.wifi_ssid).desired_width(280.0)).changed() {
                changed = true;
            }
            ui.add_space(6.0);
            ui.label(RichText::new("Optional Wi-Fi Password").size(12.0).strong());
            if ui.add(egui::TextEdit::singleline(&mut s.config.wifi_password).password(true).desired_width(280.0)).changed() {
                changed = true;
            }
            if changed {
                save_config(&s.config);
            }
            drop(s);

            if checks.adb_path.is_none() || checks.fastboot_path.is_none() {
                ui.add_space(10.0);
                if primary_btn(ui, !busy, "Download Platform Tools", p.sky, Color32::WHITE, Vec2::new(190.0, 32.0)) {
                    spawn_download_platform_tools(Arc::clone(&self.state));
                }
            }
        });
    }
}

fn load_texture_from_bytes(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR))
}

fn load_brand_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    load_texture_from_bytes(ctx, "openpod_brand_icon", include_bytes!("../assets/icon.png"))
}

fn load_hero_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    load_texture_from_bytes(ctx, "sp8096_hero_render", include_bytes!("../assets/pod-hero.png"))
}

fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut vp = egui::ViewportBuilder::default()
        .with_title("OpenPod Patcher")
        .with_inner_size([1160.0, 760.0])
        .with_min_inner_size([920.0, 620.0]);
    if let Some(icon) = load_app_icon() {
        vp = vp.with_icon(Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport: vp,
        ..Default::default()
    };
    eframe::run_native(
        "OpenPod Patcher",
        options,
        Box::new(|cc| Ok(Box::new(PodToolApp::new(cc)))),
    )
}
