#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
pub mod platform;
pub use arch::smu_features as smu_features;
pub use io::import as import_formats;
pub use platform::advance_os as advance_os;
pub use platform::gpu_telemetry as gpu_telemetry;
pub use platform::macos_ioreg as macos_ioreg;
pub use ui::more_popups as more_popups;
pub mod ui;
pub use ui::cards as card_layout;
pub use ui::curve_plot as curve_plot;
pub use ui::safe_presets as safe_presets;
pub use ui::save_diff_modal as save_diff_modal;
pub use ui::theme as ui_theme;
pub mod io;
pub use io::export as export_formats;
pub use io::ppt as io_ppt;
pub use io::vbios as vbios;
pub mod arch;
pub use arch::detect as ppt_arch;
pub use arch::polaris as pptable_polaris;
pub use arch::rdna1 as pptable_rdna1;
pub use arch::rdna2 as pptable_rdna2;
pub use arch::rdna3 as pptable_rdna3;
pub use arch::vega as pptable_vega;
mod cli;
mod tabs;

use eframe::egui;

fn main() -> eframe::Result<()> {
    if cli::try_run_cli() {
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: {
            let mut vp = egui::ViewportBuilder::default().with_app_id("navitune");
            if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
                vp = vp.with_icon(std::sync::Arc::new(icon));
            }
            vp
        }
            .with_inner_size(crate::ui_theme::load_saved_window_size())
            .with_min_inner_size([580.0, 500.0])
            .with_resizable(true)
            .with_transparent(!crate::ui_theme::load_low_gpu_config()),
        #[cfg(target_os = "windows")]
        renderer: eframe::Renderer::Glow,
        vsync: true,
        multisampling: 0,
        ..Default::default()
    };
    eframe::run_native(
        "NaviTune — PowerPlay Editor",
        options,
        Box::new(|cc| {
            crate::ui_theme::apply_modern_theme(&cc.egui_ctx);
            crate::ui_theme::log_debug("APP", &format!("NaviTune v{} started ({}/{})", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH));
            let mut app = PowerPlayApp::default();
            app.refresh_ioreg_gpus();
            app.selected_gpu = usize::MAX;
            Ok(Box::new(app))
        }),
    )
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Features,
    OcLimits,
    Power,
    Frequency,
    Curve,
    Fan,
    Calc,
    Classic,
    More,
    Log,
}

impl Tab {
    fn icon_badge(self) -> (&'static str, egui::Color32) {
        match self {
            Self::Features => ("⚙", egui::Color32::from_rgb(10, 132, 255)),
            Self::OcLimits => ("🚀", egui::Color32::from_rgb(255, 69, 58)),
            Self::Power => ("⚡", egui::Color32::from_rgb(255, 159, 10)),
            Self::Frequency => ("⏱", egui::Color32::from_rgb(94, 92, 230)),
            Self::Curve => ("📈", egui::Color32::from_rgb(191, 90, 242)),
            Self::Fan => ("❄", egui::Color32::from_rgb(50, 173, 230)),
            Self::Calc => ("🧮", egui::Color32::from_rgb(48, 209, 88)),
            Self::Classic => ("🎛", egui::Color32::from_rgb(255, 55, 95)),
            Self::More => ("🛠", egui::Color32::from_rgb(120, 128, 142)),
            Self::Log => ("🔍", egui::Color32::from_rgb(40, 180, 165)),
        }
    }

    fn is_dirty(self, app: &PowerPlayApp) -> bool {
        if app.raw_buffer.is_empty() || app.baseline_buffer.len() != app.raw_buffer.len() {
            return false;
        }
        let b = &app.baseline_buffer;
        let r = &app.raw_buffer;
        let arch = crate::ppt_arch::PptArch::detect(r);
        let range_diff = |start: usize, end: usize| -> bool {
            end <= r.len() && r[start..end] != b[start..end]
        };
        use crate::ppt_arch::PptArch;
        match (arch, self) {
            // RDNA 2 (V4_9)
            (PptArch::Rdna2, Self::Features) => range_diff(0x0C2, 0x0D2) || range_diff(0x326, 0x32E),
            (PptArch::Rdna2, Self::OcLimits) => range_diff(0x0E2, 0x252),
            (PptArch::Rdna2, Self::Power) => range_diff(0x32E, 0x356) || range_diff(0x380, 0x388) || range_diff(0x3A6, 0x3AE) || range_diff(0x66A, 0x67A),
            (PptArch::Rdna2, Self::Frequency) => range_diff(0x52E, 0x5DE) || range_diff(0x6F6, 0x6FE),
            (PptArch::Rdna2, Self::Curve) => range_diff(0x356, 0x368) || range_diff(0x3B2, 0x3C2) || range_diff(0x74E, 0x772) || range_diff(0x7AA, 0x7D6),
            (PptArch::Rdna2, Self::Fan) => range_diff(0x6FE, 0x727),
            (PptArch::Rdna2, Self::More) => range_diff(0x38E, 0x392) || range_diff(0x5E6, 0x626) || range_diff(0x736, 0x74E) || range_diff(0x75A, 0x766) || range_diff(0x772, 0x782) || range_diff(0x80E, 0x82A),

            // RDNA 3 (V4_12)
            (PptArch::Rdna3, Self::Features) => range_diff(0x0DF, 0x0F3) || range_diff(0x344, 0x34C),
            (PptArch::Rdna3, Self::OcLimits) => range_diff(0x0FF, 0x227),
            (PptArch::Rdna3, Self::Power) => range_diff(0x350, 0x354) || range_diff(0x366, 0x36C) || range_diff(0x3B4, 0x3BC) || range_diff(0x7D4, 0x7E4),
            (PptArch::Rdna3, Self::Frequency) => range_diff(0x5EC, 0x698) || range_diff(0x810, 0x81C),
            (PptArch::Rdna3, Self::Curve) => range_diff(0x372, 0x384),
            (PptArch::Rdna3, Self::Fan) => range_diff(0x81E, 0x888),
            (PptArch::Rdna3, Self::More) => range_diff(0x3A4, 0x3A8) || range_diff(0x3C4, 0x3C8),

            // RDNA 1 (V4_5 1924B & Compact 1674B)
            (PptArch::Rdna1, Self::Features) => range_diff(0x09B, 0x0AB) || range_diff(0x0AF, 0x0B7) || range_diff(0x0C2, 0x0D2) || range_diff(0x1E6, 0x1EE),
            (PptArch::Rdna1, Self::OcLimits) => range_diff(0x02F, 0x097) || range_diff(0x0E2, 0x19E),
            (PptArch::Rdna1, Self::Power) => range_diff(0x0B7, 0x0FB) || range_diff(0x1EE, 0x216) || range_diff(0x24A, 0x252) || range_diff(0x422, 0x432),
            (PptArch::Rdna1, Self::Frequency) => range_diff(0x0FF, 0x1A7) || range_diff(0x32E, 0x39A),
            (PptArch::Rdna1, Self::Curve) => range_diff(0x66B, 0x679) || range_diff(0x216, 0x228) || range_diff(0x262, 0x26E),
            (PptArch::Rdna1, Self::Fan) => range_diff(0x679, 0x698) || range_diff(0x45E, 0x486),
            (PptArch::Rdna1, Self::More) => range_diff(0x232, 0x236) || range_diff(0x246, 0x24A),

            // Vega 20 (rev 0x0B)
            (PptArch::Vega20, Self::Features) => range_diff(0x09B, 0x0AB) || range_diff(0x115, 0x11D),
            (PptArch::Vega20, Self::OcLimits) => range_diff(0x055, 0x0FD),
            (PptArch::Vega20, Self::Power) => range_diff(0x016, 0x01C) || range_diff(0x11D, 0x165),
            (PptArch::Vega20, Self::Frequency) => range_diff(0x165, 0x1FD) || range_diff(0x33A, 0x3CE),
            (PptArch::Vega20, Self::Curve) => range_diff(0x655, 0x663),
            (PptArch::Vega20, Self::Fan) => range_diff(0x536, 0x53C) || range_diff(0x663, 0x688),

            // Vega 10 (rev 0x08) & Polaris (rev 0x07)
            (PptArch::Vega10 | PptArch::Polaris, Self::Features) => range_diff(0x013, 0x017),
            (PptArch::Vega10 | PptArch::Polaris, Self::OcLimits) => range_diff(0x017, 0x021),
            (PptArch::Vega10 | PptArch::Polaris, Self::Power | Self::Frequency | Self::Curve | Self::Fan) => range_diff(0x04A, r.len()),

            (_, Self::Calc | Self::Classic) => app.static_off_a.iter().chain(&app.static_off_b).chain(&app.static_off_c).any(|v| v.abs() > 1e-7),
            _ => false,
        }
    }

    fn sidebar_label(self) -> &'static str {
        match self {
            Self::Features => "Features",
            Self::OcLimits => "OC Limits",
            Self::Power => "Power & Rails",
            Self::Frequency => "Clocks & PCIe",
            Self::Curve => "V/F & Thermal",
            Self::Fan => "Cooling & Fan",
            Self::Calc => "SMU Calculator",
            Self::Classic => "Classic WattMan",
            Self::More => "More & Advance",
            Self::Log => "Diagnostics & Log",
        }
    }

    fn page_header(self) -> (&'static str, &'static str) {
        match self {
            Self::Features => ("OverDrive & SMU Features", "Enable or mask firmware feature bits (FeaturesToRun / PlatformCaps) and OverDrive 8 capabilities."),
            Self::OcLimits => ("OverDrive Slider Limits", "Configure driver OverDrive min/max bounds for GFX clock, memory clock, power %, and fan RPM."),
            Self::Power => ("Power, TDC & Voltage Rails", "Tune socket power limits (PPT), thermal design current (TDC), core voltage bounds, ULV, and memory rails."),
            Self::Frequency => ("Clocks, UCLK DPM & PCIe", "Set GFX, SoC, FCLK, multimedia clock ranges, memory UCLK DPM states, and PCIe link speed/lanes."),
            Self::Curve => ("V/F Curve & Thermal Limits", "Shape static quadratic V/F curves, AVFS voltage offsets, DCBTC tolerances, and thermal throttle ceilings."),
            Self::Fan => ("Cooling & 5-Point Fan Curve", "Configure Zero RPM thresholds, PWM/RPM ceilings, acoustic targets, and interactive 5-point fan curves."),
            Self::Calc => ("Universal SMU Envelope Calculator", "Simulate AVFS quadratic V(f), DCBTC droop failsafe risk, Infinity Fabric ratio, and PPT0 power headroom."),
            Self::Classic => ("Classic Adrenalin WattMan", "Edit 3-point (Min / Mid / Max) V/F curves solved directly into SMU quadratic coefficients with coupled fan scaling."),
            Self::More => ("MorePowerTool, Safe Tune & Cross-OS", "Access advanced MPT power/throttler/DFLL modals, Safe Tune presets, and macOS / Windows / Linux deployment."),
            Self::Log => ("Diagnostics, Offset Map & Parity Audit", "Inspect VBIOS headers, $PSP directories, byte-level hex offsets, and live UI-to-struct parity."),
        }
    }

    fn search_entries() -> &'static [(Tab, &'static str, &'static str, &'static str)] {
        &[
            (Tab::Features, "VCN_PG (Bit 22 — RX 6600 500 MHz Fix)", "vcn_pg bit 22 500mhz rx6600 macos features", "SMU Features"),
            (Tab::Features, "FeaturesToRun (64-bit SMU Mask)", "featurestorun smu mask dpm gfxoff baco ds_gfxclk", "SMU Features"),
            (Tab::Features, "OverDrive 8 Capabilities (od_feature_flags)", "od8 overdrive capabilities flags", "OverDrive"),
            (Tab::OcLimits, "Max OD GFX / Memory Clock (MHz)", "od_gfx_max od_mem_max slider ceiling", "OverDrive"),
            (Tab::OcLimits, "Max OD Power Limit (+%)", "od_pwr_max power slider ceiling", "OverDrive"),
            (Tab::Power, "Socket Power Limit PPT0..PPT3 (W)", "ppt0 ppt1 ppt2 ppt3 socket power limit watt 0x32e", "Power"),
            (Tab::Power, "TDC Current Limits GFX / Soc (A)", "tdc_limit_gfx tdc_limit_soc ampere 0x34e", "Current"),
            (Tab::Power, "Core GFX / Soc Voltage Min & Max (mV)", "min_voltage_gfx max_voltage_gfx mv 0x3a6", "Core Voltage"),
            (Tab::Power, "ULV Voltage Bounds & Memory VDDCI / MVDD", "ulv vddci mvdd memory voltage 0x380 0x66a", "Memory Voltage"),
            (Tab::Frequency, "GFX / SoC / FCLK Frequency Range (MHz)", "freq_gfx freq_soc freq_fclk sclk mclk infinity fabric", "Clock Limits"),
            (Tab::Frequency, "Multimedia & Display Clocks (VCLK, DCLK, DISP, PIX, PHY, DTB, DCEF)", "vclk dclk dcefclk dispclk pixclk phyclk dtbclk multimedia display 0x54e 0x55e 0x586 0x596 0x5a6 0x5b6 0x5c6", "Clock Limits"),
            (Tab::Frequency, "Memory UCLK DPM 0..3 Clocks (MHz)", "freq_uclk dpm0 dpm3 memory clock 0x57e", "Memory DPM"),
            (Tab::Frequency, "PCIe Gen Speed, Lane Count & LCLK", "pcie gen lanes lclk link 0x6f6", "PCIe"),
            (Tab::Curve, "Static V/F Curve & AVFS Offset (a, b, c)", "static_volt_gfx static_volt_offset avfs 0x74e 0x7aa", "Voltage Offset"),
            (Tab::Curve, "Thermal Throttle Limits (Edge, Hotspot, Mem)", "temp_limit edge hotspot mem vr_gfx 0x356", "Thermal"),
            (Tab::Curve, "DCBTC Droop Tolerance & GuardBand", "dcbtc dctol droop 0x7c2", "DCBTC"),
            (Tab::Fan, "Zero RPM Stop / Start Temperatures (°C)", "zero rpm fan_stop_temp fan_start_temp 0x6fe", "Fan Settings"),
            (Tab::Fan, "5-Point Fan Curve & Max RPM / Min PWM", "fan curve pwm max rpm acoustic 0x716", "Fan Curve"),
            (Tab::Calc, "Universal SMU Envelope & Droop Simulator", "calc simulator headroom 500mhz", "Calculator"),
            (Tab::Classic, "Classic WattMan 3-Point V/F Curve Solver", "classic wattman 3 point lagrange", "WattMan"),
            (Tab::More, "More Power Limits (PPT0..3, TDC & Tau)", "more power tau 0x336 0x352", "MorePowerTool"),
            (Tab::More, "Throttler Control (19-bit ThrottlerPolicy)", "throttler policy 0x38e 0x3a4", "MorePowerTool"),
            (Tab::More, "More Curve Settings (PerPartDroop, dBtcGb, VC BTC)", "dfll perpartdroop dbtcgb aginggb vc_btc 0x5ea 0x736 0x80e", "MorePowerTool"),
            (Tab::More, "DPM Debug Overrides (15-bit Mask)", "debug overrides 0x826", "MorePowerTool"),
            (Tab::More, "Safe Tune Presets (Quiet UV / Balanced OC)", "safe tune preset undervolt overclock", "Safe Tune"),
            (Tab::More, "Cross-OS Deployment (macOS / Windows / Linux)", "advance macos opencore plist kext windows reg linux sysfs systemd", "Advance"),
            (Tab::Log, "Native Offset Map & VBIOS Checksum Audit", "native offset struct vbios psp checksum audit", "Log"),
        ]
    }

    fn matches_query(self, q: &str) -> bool {
        if q.is_empty() { return true; }
        let (title, sub) = self.page_header();
        let kw = match self {
            Self::Features => "features smu bitmask overdrive vcn_pg baco gfxoff",
            Self::OcLimits => "oc limits slider ceiling max min",
            Self::Power => "power watt ppt tdp tdc ampere voltage mv vddc vddci mvdd ulv",
            Self::Frequency => "frequency mhz gfx soc fclk uclk vclk dclk dcefclk dispclk pixclk phyclk dtbclk sclk mclk memory dpm pcie gen lanes lclk",
            Self::Curve => "curve avfs vid thermal temp hotspot edge dcbtc",
            Self::Fan => "fan cooling rpm pwm zero rpm acoustic hysteresis",
            Self::Calc => "calc simulator droop 500mhz headroom",
            Self::Classic => "classic wattman 3 point lagrange",
            Self::More => "more mpt throttler debug overrides safe tune preset advance macos windows linux rom plist kext reg sysfs",
            Self::Log => "log audit offset map struct vbios psp checksum",
        };
        self.sidebar_label().to_ascii_lowercase().contains(q)
            || title.to_ascii_lowercase().contains(q)
            || sub.to_ascii_lowercase().contains(q)
            || kw.contains(q)
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum AdvanceOsTab {
    MacOS,
    Windows,
    Linux,
}

mod app;
pub use app::PowerPlayApp;


impl eframe::App for PowerPlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rect) = ctx.input(|i| i.viewport().inner_rect) { crate::ui_theme::save_window_size(ctx, rect.size()); }
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("ppt_loaded"), !self.raw_buffer.is_empty());
            d.insert_temp(egui::Id::new("ppt_baseline_gen"), self.baseline_gen);
        });
        self.handle_pending_file_dialogs(ctx);
        self.render_error_modal(ctx);

        if !ctx.wants_keyboard_input() {
            let (cmd_k, cmd_o, cmd_s, cmd_d) = ctx.input(|i| (
                i.modifiers.command && i.key_pressed(egui::Key::K),
                i.modifiers.command && i.key_pressed(egui::Key::O),
                i.modifiers.command && i.key_pressed(egui::Key::S),
                i.modifiers.command && i.key_pressed(egui::Key::D),
            ));
            if cmd_k {
                ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::new("macos_sidebar_enabled"), true);
                    d.insert_temp(egui::Id::new("macos_focus_search"), true);
                });
            }
            if cmd_o { self.load_ppt_file(); }
            if cmd_s && !self.raw_buffer.is_empty() { self.save_ppt_file(); }
            if cmd_d && !self.raw_buffer.is_empty() { self.show_save_diff_modal = true; }
        }
        if ctx.data_mut(|d| {
            let dirty = d.get_temp::<bool>(egui::Id::new("ppt_dirty")).unwrap_or(false);
            if dirty { d.insert_temp(egui::Id::new("ppt_dirty"), false); }
            dirty
        }) {
            self.sync_fields_to_buffer();
        }
        self.render_more_viewports(ctx);

        egui::TopBottomPanel::bottom("verified_status_footer")
            .exact_height(24.0)
            .show(ctx, |ui| {
                let footer_arch = crate::ppt_arch::PptArch::detect(&self.raw_buffer);
                let mut issues: Vec<&str> = Vec::new();
                if !self.raw_buffer.is_empty() {
                    if self.oc_gfx_clock[0] > self.oc_gfx_clock[1] || self.oc_mem_clock[0] > self.oc_mem_clock[1] || self.oc_power_limit[0] > self.oc_power_limit[1] {
                        issues.push("Inverted OD bounds");
                    }
                    if self.freq_gfx[0] > self.freq_gfx[1] || self.freq_soc[0] > self.freq_soc[1] || self.freq_fclk[0] > self.freq_fclk[1] {
                        issues.push("Min clock > Max clock");
                    }
                    if self.volt_gfx[0] > self.volt_gfx[1] || self.volt_soc[0] > self.volt_soc[1] {
                        issues.push("Vmin > Vmax");
                    }
                    if self.temp_limits.iter().any(|&t| !(0..=130).contains(&t)) {
                        issues.push("Thermal limit out of 0..130°C");
                    }
                }
                ui.horizontal(|ui| {
                    if !self.raw_buffer.is_empty() && footer_arch != crate::ppt_arch::PptArch::Unknown {
                        let did_str = self.vbios_buffer.as_deref()
                            .and_then(|vb| crate::vbios::inspect_vbios_info(vb, self.vbios_ppt_offset.unwrap_or(0)))
                            .map(|vi| format!(" · DID 0x{:04X}", vi.device_id))
                            .unwrap_or_default();
                        ui.colored_label(
                            egui::Color32::from_rgb(95, 200, 145),
                            egui::RichText::new(format!("{} · {} ({} B){}", footer_arch.label(), footer_arch.smu_generation(), self.raw_buffer.len(), did_str)).small(),
                        );
                    } else if !self.raw_buffer.is_empty() {
                        ui.colored_label(egui::Color32::from_rgb(245, 185, 65), egui::RichText::new(format!("Unknown Table ({} B)", self.raw_buffer.len())).small());
                    } else {
                        ui.label(egui::RichText::new("No table loaded").small().weak());
                    }
                    if ui.ctx().input(|i| i.pointer.hover_pos().is_some()) {
                        let hov = ui.ctx().data(|d| d.get_temp::<String>(egui::Id::new("hovered_field_banner")).unwrap_or_default());
                        if !hov.is_empty() {
                            ui.separator();
                            ui.colored_label(egui::Color32::from_rgb(165, 195, 235), egui::RichText::new(hov).small().monospace());
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.raw_buffer.is_empty() {
                            if issues.is_empty() {
                                ui.colored_label(egui::Color32::from_rgb(80, 210, 120), egui::RichText::new("✔ Verified").small());
                            } else {
                                ui.colored_label(egui::Color32::from_rgb(245, 185, 65), egui::RichText::new(format!("⚠ {}", issues.join(" · "))).small());
                            }
                        }
                    });
                });
            });

        egui::TopBottomPanel::bottom("bottom_action_bar")
            .exact_height(38.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("Load").clicked() {
                        self.load_ppt_file();
                    }
                    if ui.add_sized([68.0, 25.0], egui::Button::new(egui::RichText::new("Save").strong().color(egui::Color32::WHITE)).fill(egui::Color32::from_rgb(205, 48, 72))).clicked() {
                        self.save_ppt_file();
                    }
                    let mod_cnt = self.modified_byte_count();
                    let diff_lbl = if mod_cnt > 0 { format!("Diff & Save ({} B)", mod_cnt) } else { "Diff & Save".to_string() };
                    if ui.add_enabled(!self.raw_buffer.is_empty(), egui::Button::new(diff_lbl).min_size(egui::vec2(96.0, 25.0))).clicked() {
                        self.show_save_diff_modal = true;
                    }
                    ui.add_enabled_ui(!self.raw_buffer.is_empty(), |ui| {
                        ui.menu_button("Quick Export ▾", |ui| {
                            if ui.button("OpenCore DeviceProperties (.plist)").clicked() {
                                self.sync_fields_to_buffer();
                                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("pending_oc_plist_key"), "PP,PhmSoftPowerPlayTable".to_string()));
                                crate::io::spawn_save_file_dialog(
                                    crate::io::FileDialogAction::MacExportPlist,
                                    "Save File",
                                    Some("DeviceProperties.plist"),
                                    &[("OpenCore Property List (*.plist)", &["plist"])],
                                );
                                ui.close_menu();
                            }
                            if ui.button("macOS Injector (.kext)").clicked() {
                                self.sync_fields_to_buffer();
                                crate::io::spawn_save_file_dialog(
                                    crate::io::FileDialogAction::MacExportKext,
                                    "Save File",
                                    Some("RadeonPowerPlayInjector.kext"),
                                    &[],
                                );
                                ui.close_menu();
                            }
                            if ui.button("Copy Base64 / Hex Raw...").clicked() {
                                self.sync_fields_to_buffer();
                                self.show_opencore_copy_modal = true;
                                ui.close_menu();
                            }
                        });
                    });
                    if ui.add_sized([82.0, 25.0], egui::Button::new("Reset All")).clicked() {
                        self.reset_all_values();
                crate::ui::theme::append_debug_log("RESET", "User clicked Reset All");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Exit").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
            });

        self.draw_save_diff_modal(ctx);
        let sidebar_id = egui::Id::new("macos_sidebar_enabled");
        let use_sidebar = ctx.data(|d| d.get_temp::<bool>(sidebar_id).unwrap_or(true));
        let cur_arch = crate::ppt_arch::PptArch::detect(&self.raw_buffer);
        if !self.raw_buffer.is_empty() && !cur_arch.supports_tab(4) && self.active_tab == Tab::Curve {
            self.active_tab = Tab::Features;
        }

        if use_sidebar {
            egui::SidePanel::left("macos_settings_sidebar")
                .resizable(false)
                .exact_width(218.0)
                .show(ctx, |ui| {
                    ui.set_max_width(204.0);
                    ui.add_space(6.0);
                    crate::ui_theme::card_frame(ui)
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 9.0))
                        .show(ui, |ui| {
                            ui.set_width((ui.available_width() - 4.0).max(140.0));
                            let chip_title = if self.raw_buffer.is_empty() {
                                "No Table Loaded".to_string()
                            } else if cur_arch == crate::ppt_arch::PptArch::Rdna2 {
                                crate::pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes(&self.raw_buffer)
                                    .map(|t2| t2.detect_chip(&self.raw_buffer).display_name().to_string())
                                    .unwrap_or_else(|| cur_arch.label().to_string())
                            } else {
                                format!("{} ({})", cur_arch.label(), cur_arch.smu_generation())
                            };
                            ui.label(egui::RichText::new(chip_title).size(12.5).strong());
                            if !self.raw_buffer.is_empty() {
                                let mod_cnt = self.modified_byte_count();
                                ui.horizontal(|ui| {
                                    ui.small(format!("{} B", self.raw_buffer.len()));
                                    ui.small("·");
                                    if mod_cnt > 0 {
                                        ui.colored_label(
                                            egui::Color32::from_rgb(245, 95, 115),
                                            egui::RichText::new(format!("● {} B edited", mod_cnt)).small().strong(),
                                        );
                                    } else {
                                        ui.colored_label(
                                            egui::Color32::from_rgb(80, 210, 120),
                                            egui::RichText::new("✔ Stock").small(),
                                        );
                                    }
                                });
                            } else {
                                ui.small("Load .rom / .mpt / .bin");
                            }
                        });

                        ui.add_space(6.0);
                        let sb_theme_id = egui::Id::new("tahoe_theme_open");
                        let mut sb_theme_open = ctx.data(|d| d.get_temp::<bool>(sb_theme_id).unwrap_or(false));
                        let row_w = (ui.available_width() - 4.0).max(120.0);
                        let lbl = if sb_theme_open { "🎨  Theme  ▴" } else { "🎨  Theme  ▾" };
                        if ui.add(
                            egui::Button::new(egui::RichText::new(lbl).size(12.5).strong())
                                .selected(sb_theme_open)
                                .rounding(egui::Rounding::same(7.0))
                                .min_size(egui::vec2(row_w, 26.0)),
                        ).clicked() {
                            sb_theme_open = !sb_theme_open;
                            ctx.data_mut(|d| d.insert_temp(sb_theme_id, sb_theme_open));
                        }
                        if sb_theme_open {
                        ui.set_max_width(row_w);
                        ui.add_space(4.0);

                        let id_a = egui::Id::new("tahoe_glass_alpha");
                        let id_acc = egui::Id::new("tahoe_accent_color");
                        let id_base = egui::Id::new("tahoe_base_color");
                        let id_txt = egui::Id::new("tahoe_text_color");
                        let id_chk = egui::Id::new("tahoe_check_color");

                        let mut alpha = ctx.data(|d| d.get_temp::<f32>(id_a).unwrap_or(0.90));
                        let mut accent_c = ctx.data(|d| d.get_temp::<egui::Color32>(id_acc).unwrap_or(crate::ui_theme::DEFAULT_ACCENT));
                        let mut base = ctx.data(|d| d.get_temp::<egui::Color32>(id_base).unwrap_or(crate::ui_theme::DEFAULT_GLASS_BASE));
                        let mut text = ctx.data(|d| d.get_temp::<egui::Color32>(id_txt).unwrap_or(crate::ui_theme::DEFAULT_TEXT_COLOR));
                        let mut check = ctx.data(|d| d.get_temp::<egui::Color32>(id_chk).unwrap_or(crate::ui_theme::DEFAULT_CHECK_COLOR));
                        let mut low_gpu = crate::ui_theme::is_low_gpu_mode(ctx);
                        let mut changed = false;

                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                            for preset in crate::ui_theme::THEME_PRESETS {
                                if ui.small_button(preset.name).clicked() {
                                    alpha = preset.alpha;
                                    accent_c = preset.accent;
                                    base = preset.base;
                                    text = preset.text;
                                    check = preset.check;
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.small("Opacity:");
                            ui.style_mut().spacing.slider_width = (row_w - 86.0).max(56.0);
                            changed |= ui.add(egui::Slider::new(&mut alpha, 0.35..=1.0).show_value(false)).changed();
                            ui.small(format!("{:.0}%", alpha * 100.0));
                        });
                        egui::Grid::new("sb_theme_colors_grid").spacing([10.0, 4.0]).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.small("Acc");
                                changed |= ui.color_edit_button_srgba(&mut accent_c).changed();
                            });
                            ui.horizontal(|ui| {
                                ui.small("Bg ");
                                changed |= ui.color_edit_button_srgba(&mut base).changed();
                            });
                            ui.end_row();
                            ui.horizontal(|ui| {
                                ui.small("Txt");
                                changed |= ui.color_edit_button_srgba(&mut text).changed();
                            });
                            ui.horizontal(|ui| {
                                ui.small("Chk");
                                changed |= ui.color_edit_button_srgba(&mut check).changed();
                            });
                            ui.end_row();
                        });
                        ui.add_space(3.0);
                        changed |= crate::card_layout::macos_switch(ui, &mut low_gpu, "Low GPU Mode").changed();

                        if changed {
                            crate::ui_theme::apply_full_theme(ctx, alpha, accent_c, base, text, check, low_gpu);
                        }
                        }
                    ui.add_space(6.0);
                    let q_id = egui::Id::new("macos_sidebar_search");
                    let mut query = ctx.data(|d| d.get_temp::<String>(q_id).unwrap_or_default());
                    let had_query = !query.is_empty();
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgba_unmultiplied(128, 136, 150, 32))
                        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(150, 162, 185, 65)))
                        .rounding(egui::Rounding::same(7.0))
                        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
                        .show(ui, |ui| {
                            ui.set_width(186.0);
                            ui.set_max_width(186.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let te_w = if had_query { 162.0 } else { 184.0 };
                                let te_resp = ui.add(
                                    egui::TextEdit::singleline(&mut query)
                                        .frame(false)
                                        .hint_text("Search settings... (⌘K)")
                                        .desired_width(te_w),
                                );
                                if ctx.data_mut(|d| {
                                    let f = d.get_temp::<bool>(egui::Id::new("macos_focus_search")).unwrap_or(false);
                                    if f { d.insert_temp(egui::Id::new("macos_focus_search"), false); }
                                    f
                                }) {
                                    te_resp.request_focus();
                                }
                                if !query.is_empty()
                                    && ui.add(egui::Button::new(egui::RichText::new("✕").size(11.0)).frame(false)).clicked()
                                {
                                    query.clear();
                                }
                            });
                        });
                    ctx.data_mut(|d| d.insert_temp(q_id, query.clone()));
                    ui.add_space(6.0);

                    let q_low = query.trim().to_ascii_lowercase();
                    let accent = ctx.style().visuals.selection.bg_fill;
                    egui::ScrollArea::vertical().id_salt("macos_sidebar_scroll").auto_shrink([false, false]).show(ui, |ui| {
                        let groups: [(&str, &[Tab]); 3] = [
                            ("TUNING", &[Tab::Features, Tab::OcLimits, Tab::Power, Tab::Frequency, Tab::Curve, Tab::Fan]),
                            ("SIMULATION", &[Tab::Calc, Tab::Classic]),
                            ("TOOLS & SYSTEM", &[Tab::More, Tab::Log]),
                        ];
                        for (cat, tabs) in groups {
                            let visible_tabs: Vec<Tab> = tabs.iter().copied().filter(|&tb| {
                                if !self.raw_buffer.is_empty() && !cur_arch.supports_tab(4) && tb == Tab::Curve {
                                    return false;
                                }
                                tb.matches_query(&q_low)
                            }).collect();
                            if visible_tabs.is_empty() { continue; }
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(cat)
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(142, 152, 170)),
                            );
                            ui.add_space(2.0);
                            for tb in visible_tabs {
                                let selected = self.active_tab == tb;
                                let dirty = tb.is_dirty(self);
                                let (icon_glyph, badge_col) = tb.icon_badge();
                                let row_w = (ui.available_width() - 4.0).max(120.0);
                                let fill = if selected { accent } else { egui::Color32::TRANSPARENT };
                                let txt_col = if selected {
                                    egui::Color32::WHITE
                                } else {
                                    ui.style().visuals.text_color()
                                };
                                let (rect, resp) = ui.allocate_exact_size(egui::vec2(row_w, 27.0), egui::Sense::click());
                                if resp.hovered() && !selected {
                                    ui.painter().rect_filled(
                                        rect,
                                        egui::Rounding::same(7.0),
                                        egui::Color32::from_rgba_unmultiplied(150, 160, 180, 32),
                                    );
                                } else if selected {
                                    ui.painter().rect_filled(rect, egui::Rounding::same(7.0), fill);
                                }
                                let badge_rect = egui::Rect::from_min_size(
                                    egui::pos2(rect.min.x + 6.0, rect.center().y - 9.0),
                                    egui::vec2(18.0, 18.0),
                                );
                                ui.painter().rect_filled(badge_rect, egui::Rounding::same(4.5), badge_col);
                                ui.painter().text(
                                    badge_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    icon_glyph,
                                    egui::FontId::proportional(11.0),
                                    egui::Color32::WHITE,
                                );
                                ui.painter().text(
                                    egui::pos2(badge_rect.max.x + 8.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    tb.sidebar_label(),
                                    egui::FontId::proportional(12.8),
                                    txt_col,
                                );
                                if dirty {
                                    let dot_col = if selected {
                                        egui::Color32::WHITE
                                    } else {
                                        egui::Color32::from_rgb(245, 75, 95)
                                    };
                                    ui.painter().circle_filled(
                                        egui::pos2(rect.max.x - 10.0, rect.center().y),
                                        3.5,
                                        dot_col,
                                    );
                                }
                                if resp.clicked() {
                                    self.active_tab = tb;
                                }
                            }
                            ui.add_space(4.0);
                        }
                        if !q_low.is_empty() {
                            let field_hits: Vec<(Tab, &str, &str)> = Tab::search_entries()
                                .iter()
                                .filter(|(tb, lbl, kw, _)| {
                                    if !self.raw_buffer.is_empty() && !cur_arch.supports_tab(4) && *tb == Tab::Curve {
                                        return false;
                                    }
                                    lbl.to_ascii_lowercase().contains(&q_low) || kw.contains(&q_low)
                                })
                                .map(|(tb, lbl, _, card_kw)| (*tb, *lbl, *card_kw))
                                .collect();
                            if !field_hits.is_empty() {
                                ui.separator();
                                ui.label(
                                    egui::RichText::new("MATCHING SETTINGS")
                                        .size(10.5)
                                        .strong()
                                        .color(egui::Color32::from_rgb(142, 152, 170)),
                                );
                                ui.add_space(2.0);
                                for (tb, lbl, card_kw) in field_hits.into_iter().take(8) {
                                    let row_w = (ui.available_width() - 4.0).max(120.0);
                                    let full_lbl = format!("{} › {}", tb.sidebar_label(), lbl);
                                    let btn = egui::Button::new(
                                        egui::RichText::new(&full_lbl).size(11.3),
                                    )
                                    .truncate()
                                    .fill(egui::Color32::from_rgba_unmultiplied(140, 155, 185, 24))
                                    .rounding(egui::Rounding::same(6.0));
                                    if ui.add_sized([row_w, 24.0], btn).on_hover_text(&full_lbl).clicked() {
                                        self.active_tab = tb;
                                        ctx.data_mut(|d| {
                                            d.insert_temp(egui::Id::new("macos_search_jump_banner"), format!("{} › {}", tb.sidebar_label(), lbl));
                                            d.insert_temp(egui::Id::new("macos_search_target_card"), card_kw.to_string());
                                            d.insert_temp(egui::Id::new("macos_search_scroll_once"), true);
                                        });
                                    }
                                }
                            }
                        }


                    });
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            crate::ui_theme::card_frame(ui).inner_margin(6.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                let win_title = if let Some(ref f) = self.loaded_file {
                    format!("NaviTune — {}", f.file_name().unwrap_or_default().to_string_lossy())
                } else {
                    "NaviTune — PowerPlay Editor".to_string()
                };
                let last_title_id = egui::Id::new("last_win_title");
                let prev_title = ctx.data(|d| d.get_temp::<String>(last_title_id).unwrap_or_default());
                if prev_title != win_title {
                    ctx.data_mut(|d| d.insert_temp(last_title_id, win_title.clone()));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(win_title));
                }
                let current_text = self.gpus.get(self.selected_gpu).cloned().unwrap_or_else(|| "Select GPU Path...".into());
                let mut picked_gpu: Option<usize> = None;
                egui::ComboBox::from_id_salt("gpu_selector")
                    .width((ui.available_width() - if use_sidebar { 80.0 } else { 154.0 }).max(140.0))
                    .selected_text(current_text)
                    .show_ui(ui, |ui| {
                        for (i, gpu) in self.gpus.iter().enumerate() {
                            if ui.selectable_value(&mut self.selected_gpu, i, gpu).clicked() {
                                picked_gpu = Some(i);
                            }
                        }
                    });
                if let Some(idx) = picked_gpu {
                    self.select_ioreg_gpu(idx);
                }
                let id_open = egui::Id::new("tahoe_theme_open");
                let mut theme_open = ctx.data(|d| d.get_temp::<bool>(id_open).unwrap_or(false));
                let mut sb_on = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("macos_sidebar_enabled")).unwrap_or(true));
                if !sb_on && ui.add_sized([68.0, 22.0], egui::Button::new("Theme").selected(theme_open)).clicked() {
                    theme_open = !theme_open;
                    ctx.data_mut(|d| d.insert_temp(id_open, theme_open));
                }
                let sb_fill = if sb_on { egui::Color32::from_rgba_unmultiplied(150, 162, 185, 42) } else { egui::Color32::TRANSPARENT };
                let sb_btn = egui::Button::new(egui::RichText::new("Sidebar").size(12.0))
                    .fill(sb_fill)
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(150, 162, 185, 75)))
                    .rounding(egui::Rounding::same(6.0));
                if ui.add_sized([66.0, 22.0], sb_btn).on_hover_text("Toggle macOS System Settings Sidebar vs Classic Top Tabs").clicked() {
                    sb_on = !sb_on;
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("macos_sidebar_enabled"), sb_on));
                }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let was_on = self.live_telemetry_on;
                    crate::card_layout::macos_switch(ui, &mut self.live_telemetry_on, "Live Telemetry");
                    if !self.live_telemetry_on && was_on {
                        if let Some(stop) = self.telemetry_stop.take() {
                            stop.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                    } else if self.live_telemetry_on && !was_on {
                        if let Some(prev_stop) = self.telemetry_stop.take() {
                            prev_stop.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                        self.telemetry_stop = Some(stop.clone());
                        let shared = self.telemetry_data.clone();
                        std::thread::spawn(move || {
                            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                                let sample = crate::gpu_telemetry::poll_gpu_telemetry();
                                if let Ok(mut guard) = shared.lock() { *guard = sample; }
                                for _ in 0..10 {
                                    if stop.load(std::sync::atomic::Ordering::Relaxed) { return; }
                                    std::thread::sleep(std::time::Duration::from_millis(100));
                                }
                            }
                        });
                    }
                    if self.live_telemetry_on {
                        ctx.request_repaint_after(std::time::Duration::from_secs(1));
                        if let Ok(t) = self.telemetry_data.lock() {
                            if t.valid {
                                let vram_str = if t.vram_total_mb > 0 {
                                    format!(" | VRAM: {}/{} MB", t.vram_used_mb, t.vram_total_mb)
                                } else if t.vram_used_mb > 0 {
                                    format!(" | VRAM: {} MB", t.vram_used_mb)
                                } else {
                                    String::new()
                                };
                                ui.colored_label(
                                    egui::Color32::from_rgb(72, 235, 148),
                                    egui::RichText::new(format!(
                                        "GFX: {} MHz | MEM: {} MHz | Temp: {}°C (Hot {}°C) | Load: {}% | Power: {} W | Fan: {} RPM ({}%){}",
                                        t.gfx_mhz, t.mem_mhz, t.temp_c, t.hotspot_c, t.load_pct, t.power_w, t.fan_rpm, t.fan_pct, vram_str
                                    )).monospace(),
                                );
                            } else {
                                ui.colored_label(egui::Color32::from_rgb(165, 175, 195), "Polling GPU sensors...");
                            }
                        }
                    } else {
                        ui.colored_label(egui::Color32::from_rgb(140, 150, 170), "Click Live Telemetry to monitor real-time GFX/MEM clocks, temp, power & fan.");
                    }
                });
                let theme_open = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("tahoe_theme_open")).unwrap_or(false));
                if theme_open && !use_sidebar {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        let id_a = egui::Id::new("tahoe_glass_alpha");
                        let id_acc = egui::Id::new("tahoe_accent_color");
                        let id_base = egui::Id::new("tahoe_base_color");
                        let id_txt = egui::Id::new("tahoe_text_color");
                        let id_chk = egui::Id::new("tahoe_check_color");

                        let mut alpha = ctx.data(|d| d.get_temp::<f32>(id_a).unwrap_or(0.90));
                        let mut accent = ctx.data(|d| d.get_temp::<egui::Color32>(id_acc).unwrap_or(crate::ui_theme::DEFAULT_ACCENT));
                        let mut base = ctx.data(|d| d.get_temp::<egui::Color32>(id_base).unwrap_or(crate::ui_theme::DEFAULT_GLASS_BASE));
                        let mut text = ctx.data(|d| d.get_temp::<egui::Color32>(id_txt).unwrap_or(crate::ui_theme::DEFAULT_TEXT_COLOR));
                        let mut check = ctx.data(|d| d.get_temp::<egui::Color32>(id_chk).unwrap_or(crate::ui_theme::DEFAULT_CHECK_COLOR));
                        let mut low_gpu = crate::ui_theme::is_low_gpu_mode(ctx);
                        let mut changed = false;

                        for preset in crate::ui_theme::THEME_PRESETS {
                            if ui.small_button(preset.name).clicked() {
                                alpha = preset.alpha;
                                accent = preset.accent;
                                base = preset.base;
                                text = preset.text;
                                check = preset.check;
                                changed = true;
                            }
                        }
                        ui.separator();
                        ui.small("Opacity:");
                        changed |= ui.add(egui::Slider::new(&mut alpha, 0.35..=1.0).show_value(false)).changed();
                        ui.small(format!("{:.0}%", alpha * 100.0));
                        ui.small("Accent:");
                        changed |= ui.color_edit_button_srgba(&mut accent).changed();
                        ui.small("Glass:");
                        changed |= ui.color_edit_button_srgba(&mut base).changed();
                        ui.small("Text:");
                        changed |= ui.color_edit_button_srgba(&mut text).changed();
                        ui.small("Tick:");
                        changed |= ui.color_edit_button_srgba(&mut check).changed();
                        ui.separator();
                        changed |= crate::card_layout::macos_switch(ui, &mut low_gpu, "Low GPU Mode").changed();

                        if changed {
                            crate::ui_theme::apply_full_theme(ctx, alpha, accent, base, text, check, low_gpu);
                        }
                    });
                }
            });
            ui.add_space(6.0);
            let sb_active = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("macos_sidebar_enabled")).unwrap_or(true));
            if sb_active {
                let (pg_title, pg_sub) = self.active_tab.page_header();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(pg_title).size(17.5).strong());
                    let jump_id = egui::Id::new("macos_search_jump_banner");
                    let jump_txt = ctx.data(|d| d.get_temp::<String>(jump_id).unwrap_or_default());
                    if !jump_txt.is_empty() {
                        ui.add_space(8.0);
                        ui.colored_label(
                            egui::Color32::from_rgb(90, 185, 255),
                            egui::RichText::new(format!("🔎 {}", jump_txt)).small().strong(),
                        );
                        if ui.small_button("✕").clicked() {
                            ctx.data_mut(|d| {
                                d.remove::<String>(jump_id);
                                d.remove::<String>(egui::Id::new("macos_search_target_card"));
                            });
                        }
                    }
                });
                ui.label(egui::RichText::new(pg_sub).size(11.8).weak());
            } else {
                ui.horizontal_wrapped(|ui| {
                    for (tab, label) in [
                        (Tab::Features, "Features"),
                        (Tab::OcLimits, "OC Limits"),
                        (Tab::Power, "Power"),
                        (Tab::Frequency, "Frequency"),
                        (Tab::Curve, "Curve"),
                        (Tab::Fan, "Fan"),
                        (Tab::Calc, "Calc"),
                        (Tab::Classic, "Classic"),
                        (Tab::More, "More"),
                        (Tab::Log, "Log"),
                    ] {
                        let cur_arch = crate::ppt_arch::PptArch::detect(&self.raw_buffer);
                        if !self.raw_buffer.is_empty() && !cur_arch.supports_tab(4) && tab == Tab::Curve {
                            continue;
                        }
                        ui.selectable_value(&mut self.active_tab, tab, label);
                    }
                });
            }
            ui.separator();

            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                match self.active_tab {
                    Tab::Features => self.draw_features_tab(ui),
                    Tab::OcLimits => self.draw_oc_limits_tab(ui),
                    Tab::Power => self.draw_power_tab(ui),
                    Tab::Frequency => self.draw_frequency_tab(ui),
                    Tab::Curve => self.draw_curve_tab(ui),
                    Tab::Fan => self.draw_fan_tab(ui),
                    Tab::Calc => self.draw_calc_tab(ui),
                    Tab::Classic => self.draw_classic_tab(ui),
                    Tab::More => self.render_debug_more(ui),
                    Tab::Log => self.draw_log(ui),
                }
            });
        });
    }
}



fn draw_tracked_drag<Num: egui::emath::Numeric + PartialEq + Copy + Send + Sync + 'static>(
    ui: &mut egui::Ui,
    val: &mut Num,
    width: f32,
    speed: f64,
    fixed_decimals: Option<usize>,
    is_modified: impl Fn(Num, Num) -> bool,
) {
    let loaded = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new("ppt_loaded")).unwrap_or(false));
    let gen = ui.ctx().data(|d| d.get_temp::<u64>(egui::Id::new("ppt_baseline_gen")).unwrap_or(0));
    if !loaded {
        let mut empty = String::new();
        ui.add_sized([width, 20.0], egui::TextEdit::singleline(&mut empty).font(egui::TextStyle::Monospace).interactive(false));
        return;
    }

    let base_id = egui::Id::new(("factory_base", gen, val as *const Num as usize));
    let base_val = ui.ctx().data_mut(|d| {
        if let Some(v) = d.get_temp::<Num>(base_id) {
            v
        } else {
            d.insert_temp(base_id, *val);
            *val
        }
    });

    let modified = is_modified(*val, base_val);
    ui.scope(|ui| {
        ui.style_mut().override_font_id = Some(egui::FontId::monospace(12.5));
        if !modified {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.bg_fill = egui::Color32::from_rgba_unmultiplied(128, 134, 144, 34);
            vis.widgets.inactive.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(128, 134, 144, 34);
            vis.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(135, 142, 154, 75));
            vis.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(162, 170, 184));
            vis.widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(128, 134, 144, 52);
            vis.widgets.hovered.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(128, 134, 144, 52);
            vis.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(165, 174, 190, 120));
        } else {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.bg_fill = egui::Color32::from_rgba_unmultiplied(185, 35, 52, 55);
            vis.widgets.inactive.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(185, 35, 52, 55);
            vis.widgets.inactive.bg_stroke = egui::Stroke::new(1.25_f32, egui::Color32::from_rgb(240, 70, 90));
            vis.widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(205, 45, 65, 75);
            vis.widgets.hovered.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(205, 45, 65, 75);
            vis.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 95, 115));
            vis.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 95, 115));
        }
        let card_title = ui.ctx().data(|d| d.get_temp::<String>(egui::Id::new("cur_card_title")).unwrap_or_default());
        let (field_lbl, field_tag) = ui.ctx().data(|d| d.get_temp::<(String, String)>(egui::Id::new("cur_field_info")).unwrap_or_default());
        let (col_u0, col_u1) = ui.ctx().data(|d| d.get_temp::<(String, String)>(egui::Id::new("cur_col_units")).unwrap_or_default());
        let box_idx = ui.ctx().data(|d| d.get_temp::<usize>(egui::Id::new("cur_box_idx")).unwrap_or(0));
        let col_u = if box_idx == 1 { col_u1.as_str() } else { col_u0.as_str() };
        let unit_suffix: &str = if !col_u.is_empty() || (box_idx == 1 && !col_u0.is_empty()) {
            col_u
        } else if field_tag.starts_with("pcie_") || field_tag.contains("ctrl") || field_tag.starts_with("fan_mode") || field_tag.starts_with("fan_hyst") {
            ""
        } else if field_lbl.contains("(°C)") || card_title.contains("(°C)") || field_tag.contains("temp") || field_tag.contains("tvmin") {
            " °C"
        } else if field_lbl.contains("(MHz)") || card_title.contains("(MHz)") || field_tag.contains("freq") || field_tag.contains("lclk") || field_tag.contains("od_gfx") || field_tag.contains("od_mem") || field_tag.contains("gfx_clock") || field_tag.contains("fclk_boost") {
            " MHz"
        } else if field_lbl.contains("(mV)") || card_title.contains("(mV)") || field_tag.contains("volt") || field_tag.contains("ulv") || field_tag.contains("vmin") || field_tag.contains("dcbtc") || field_tag.contains("dctol") {
            " mV"
        } else if field_lbl.contains("(W)") || field_tag.contains("power_limit") {
            " W"
        } else if field_lbl.contains("(A)") || field_tag.contains("tdc") {
            " A"
        } else if field_lbl.contains("(RPM)") || field_tag.contains("rpm") || field_tag.contains("acoustic") {
            " RPM"
        } else if field_lbl.contains("(%)") || field_tag.contains("pwm") || field_tag.contains("od_pwr") {
            " %"
        } else {
            ""
        };
        let mut dv = egui::DragValue::new(val).speed(speed);
        if !unit_suffix.is_empty() {
            dv = dv.suffix(unit_suffix);
        }
        if let Some(dec) = fixed_decimals {
            dv = dv.fixed_decimals(dec);
        }
        let resp = ui.add_sized([width, 20.0], dv);
        if resp.changed() {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ppt_dirty"), true));
        }
        if resp.hovered() || resp.dragged() {
            let info_text = if field_tag.is_empty() {
                format!("{} › {}", card_title, field_lbl)
            } else {
                format!("{} › {} ({})", card_title, field_lbl, field_tag)
            };
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("hovered_field_banner"), info_text.clone()));
            let tip = if modified {
                let cur_f = val.to_f64();
                let base_f = base_val.to_f64();
                let delta = cur_f - base_f;
                if fixed_decimals.is_some() {
                    format!("{}\nCurrent: {:.6}  |  Factory: {:.6}  ({:+.6})", info_text, cur_f, base_f, delta)
                } else {
                    format!("{}\nCurrent: {:.0}{}  |  Factory: {:.0}{}  ({:+.0}{})", info_text, cur_f, unit_suffix, base_f, unit_suffix, delta, unit_suffix)
                }
            } else {
                format!("{}\nFactory default (unmodified)", info_text)
            };
            resp.on_hover_text(tip);
        }
    });
}

pub fn num_box(ui: &mut egui::Ui, val: &mut i32, width: f32) {
    let w = width;
    draw_tracked_drag(ui, val, w, 1.0, None, |cur, base| cur != base);
}

pub fn float_box(ui: &mut egui::Ui, val: &mut f64, width: f32) {
    let w = width;
    draw_tracked_drag(ui, val, w, 0.001, Some(6), |cur, base| (cur - base).abs() > 1e-7);
}

pub fn dec_box(ui: &mut egui::Ui, val: &mut f64, width: f32) {
    let w = width;
    draw_tracked_drag(ui, val, w, 1.0, Some(0), |cur, base| (cur - base).abs() > 0.5);
}

impl PowerPlayApp {
    pub fn reset_all_values(&mut self) {
        crate::ui_theme::log_debug("RESET", "Reset all UI state and cleared loaded table");
        let gpus = self.gpus.clone();
        let entries = self.ioreg_entries.clone();
        let live_on = self.live_telemetry_on;
        let telem = self.telemetry_data.clone();
        let active_tab = self.active_tab;
        let advance_os_tab = self.advance_os_tab;
        let prev_gen = self.baseline_gen;
        *self = Self::default();
        self.gpus = gpus;
        self.ioreg_entries = entries;
        self.selected_gpu = usize::MAX;
        self.live_telemetry_on = live_on;
        self.telemetry_data = telem;
        self.active_tab = active_tab;
        self.advance_os_tab = advance_os_tab;
        self.baseline_gen = prev_gen.wrapping_add(1);
    }

    pub fn refresh_ioreg_gpus(&mut self) {
        let entries = crate::macos_ioreg::scan_ioreg_gpus();
        self.selected_gpu = usize::MAX;
        if entries.is_empty() {
            self.ioreg_entries = Vec::new();
            self.gpus = vec!["[0] No AMD GPU detected".to_string()];
        } else {
            self.gpus = entries
                .iter()
                .enumerate()
                .map(|(i, e)| format!("[{}] {}", i, e.label))
                .collect();
            self.ioreg_entries = entries;
        }
    }

    pub fn select_ioreg_gpu(&mut self, idx: usize) {
        self.selected_gpu = idx;
        if let Some(entry) = self.ioreg_entries.get(idx).cloned() {
            if let Some(bytes) = entry.ppt_bytes {
                crate::ui_theme::log_debug("GPU", &format!("Selected IOReg GPU [{}]: {} ({} B)", idx, entry.label, bytes.len()));
                self.vbios_buffer = None;
                self.vbios_ppt_offset = None;
                self.loaded_file = None;
                #[cfg(target_os = "linux")]
                let len_cur = bytes.len();
                self.apply_ppt_bytes(bytes, &entry.label);
                #[cfg(target_os = "linux")]
                if let Ok(stock) = std::fs::read("/etc/navitune/stock_pp_table.bin") {
                    if stock.len() == len_cur {
                        self.baseline_buffer = stock;
                        self.baseline_gen = self.baseline_gen.wrapping_add(1);
                    }
                }
            } else {
                self.status_msg = format!("Selected {} (no PP_PhmSoftPowerPlayTable in IORegistry)", entry.label);
            }
        }
    }
}
