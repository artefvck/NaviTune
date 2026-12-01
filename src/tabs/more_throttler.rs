use crate::card_layout::draw_card;
use crate::ppt_arch::PptArch;
use crate::PowerPlayApp;
use eframe::egui;

const THROTTLER_LEFT: [(usize, &str); 10] = [
    (1, "TEMP_EDGE"), (2, "TEMP_HOTSPOT"), (3, "TEMP_MEM"), (4, "TEMP_VR_GFX"),
    (5, "TEMP_VR_MEM0"), (6, "TEMP_VR_MEM1"), (7, "TEMP_VR_SOC"),
    (8, "TEMP_LIQUID0"), (9, "TEMP_LIQUID1"), (10, "TEMP_PLX"),
];

const THROTTLER_RIGHT: [(usize, &str); 9] = [
    (11, "TDC_GFX"), (12, "TDC_SOC"), (13, "PPT0"), (14, "PPT1"),
    (15, "PPT2"), (16, "PPT3"), (17, "FIT"), (18, "PPM"), (19, "APCC"),
];

const DPM_OVERRIDE_LEFT: [(usize, &str); 8] = [
    (0, "DISABLE_FCLK_PID"), (1, "DISABLE_UCLK_PID"),
    (2, "DISABLE_VOLT_LINK_VCN_FCLK"), (3, "ENABLE_FREQ_LINK_VCLK_FCLK"),
    (4, "ENABLE_FREQ_LINK_DCLK_FCLK"), (5, "ENABLE_FREQ_LINK_GFXCLK_SOCCLK"),
    (6, "ENABLE_FREQ_LINK_GFXCLK_UCLK"), (7, "DISABLE_VOLT_LINK_DCE_FCLK"),
];

const DPM_OVERRIDE_RIGHT: [(usize, &str); 7] = [
    (8, "DISABLE_VOLT_LINK_MP0_SOCCLK"), (9, "DISABLE_DFLL_PLL_SHUTDOWN"),
    (10, "DISABLE_MEMORY_TEMPERATURE_READ"), (11, "DISABLE_VOLT_LINK_VCN_DCEFCLK"),
    (12, "DISABLE_FAST_FCLK_TIMER"), (13, "DISABLE_VCN_PG"), (14, "DISABLE_FMAX_VMAX"),
];

impl PowerPlayApp {
    pub(crate) fn render_more_throttler_card(&mut self, ui: &mut egui::Ui) {
        draw_card(ui, "Throttler Control", |ui| {
            ui.vertical_centered(|ui| {
                let arch = PptArch::detect(&self.raw_buffer);
                let mpt = arch.mpt_layout(&self.raw_buffer);
                if let Some((off, valid_bits)) = mpt.throttler_policy {
                    let mask = u32::from_le_bytes([
                        self.raw_buffer[off], self.raw_buffer[off + 1],
                        self.raw_buffer[off + 2], self.raw_buffer[off + 3],
                    ]);
                    let active = (mask & valid_bits).count_ones();
                    ui.small(format!("Active: {} / 19  |  Hotspot: {} °C", active, self.temp_limits[1]));
                } else if arch.has_thermal_limits_array() {
                    ui.small(format!("Edge: {} °C  |  Hotspot: {} °C ({})", self.temp_limits[0], self.temp_limits[1], arch.smu_generation()));
                } else {
                    ui.small(format!("{} ({}) — Thermal SubTable", arch.label(), arch.smu_generation()));
                }
                ui.add_space(4.0);
                let id = egui::Id::new("mpt_modal_throttler_open");
                let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
                if ui.add_sized([180.0, 28.0], egui::Button::new("Throttler")).clicked() {
                    open = !open;
                    ui.ctx().data_mut(|d| d.insert_temp(id, open));
                }
            });
        });
    }
    pub(crate) fn render_mpt_throttler_modal(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new("mpt_modal_throttler_open");
        let mut open = ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        if !open { return; }
        let mut win_open = true;
        let arch = PptArch::detect(&self.raw_buffer);
        let mpt = arch.mpt_layout(&self.raw_buffer);
        egui::Window::new(format!("Throttler Settings ({} · {})", arch.label(), arch.smu_generation()))
            .open(&mut win_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                if self.raw_buffer.is_empty() { ui.label("No table loaded."); return; }
                if let Some((off, _)) = mpt.throttler_policy {
                    let mut mask = u32::from_le_bytes([
                        self.raw_buffer[off], self.raw_buffer[off + 1],
                        self.raw_buffer[off + 2], self.raw_buffer[off + 3],
                    ]);
                    let mut changed = false;
                    ui.columns(2, |cols| {
                        for (bit, name) in THROTTLER_LEFT {
                            let mut en = (mask & (1 << bit)) != 0;
                            if crate::ui_theme::green_checkbox(&mut cols[0], &mut en, name).changed() {
                                if en { mask |= 1 << bit; } else { mask &= !(1 << bit); }
                                changed = true;
                            }
                        }
                        for (bit, name) in THROTTLER_RIGHT {
                            let mut en = (mask & (1 << bit)) != 0;
                            if crate::ui_theme::green_checkbox(&mut cols[1], &mut en, name).changed() {
                                if en { mask |= 1 << bit; } else { mask &= !(1 << bit); }
                                changed = true;
                            }
                        }
                    });
                    if changed {
                        self.raw_buffer[off..off + 4].copy_from_slice(&mask.to_le_bytes());
                        self.sync_raw_to_app_fields();
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.small(format!("ThrottlerPolicy @ 0x{:03X} = 0x{:08X}", off, mask));
                        let mpt_std: u32 = (1 << 2) | (1 << 3) | (1 << 11) | (1 << 12) | (1 << 13);
                        if mask != mpt_std && ui.small_button("MPT Standard (5)").clicked() {
                            self.raw_buffer[off..off + 4].copy_from_slice(&mpt_std.to_le_bytes());
                            self.sync_raw_to_app_fields();
                        }
                        if !self.baseline_buffer.is_empty() && off + 4 <= self.baseline_buffer.len() {
                            let base_mask = u32::from_le_bytes([
                                self.baseline_buffer[off], self.baseline_buffer[off + 1],
                                self.baseline_buffer[off + 2], self.baseline_buffer[off + 3],
                            ]);
                            if mask != base_mask && ui.small_button("Reset").clicked() {
                                self.raw_buffer[off..off + 4].copy_from_slice(&base_mask.to_le_bytes());
                                self.sync_raw_to_app_fields();
                            }
                        }
                    });
                } else {
                    ui.weak(format!("ThrottlerPolicy bitmask is not present in {} ({}); edit TempLimit below.", arch.label(), arch.smu_generation()));
                }

                if arch.has_thermal_limits_array() {
                    ui.separator();
                    ui.strong("TempLimit (°C) — Synced with Curve & Safe Tune");
                    let mut temp_changed = false;
                    let labels = ["Edge", "Hotspot", "Mem", "VR_GFX", "VR_Mem0", "VR_Mem1", "VR_Soc", "Liquid0", "Liquid1"];
                    let max_t = arch.effective_temp_entries(&self.raw_buffer).min(9);
                    egui::Grid::new("mpt_thr_temp_grid").spacing([8.0, 4.0]).show(ui, |ui| {
                        for i in 0..max_t {
                            ui.horizontal(|ui| {
                                ui.label(labels[i]);
                                if ui.add_sized([48.0, 19.0], egui::DragValue::new(&mut self.temp_limits[i]).range(0..=150)).changed() {
                                    temp_changed = true;
                                }
                            });
                            if i % 3 == 2 { ui.end_row(); }
                        }
                    });
                    if temp_changed { self.sync_fields_to_buffer(); }
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_sized([76.0, 24.0], egui::Button::new("OK")).clicked() { open = false; }
                    });
                });
            });
        if !win_open { open = false; }
        ctx.data_mut(|d| d.insert_temp(id, open));
    }

    pub(crate) fn render_mpt_dpm_overrides_modal(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new("mpt_modal_dpm_open");
        let mut open = ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        if !open { return; }
        let mut win_open = true;
        let arch = PptArch::detect(&self.raw_buffer);
        let mpt = arch.mpt_layout(&self.raw_buffer);
        egui::Window::new(format!("Debug DPM Overrides ({} · {})", arch.label(), arch.smu_generation()))
            .open(&mut win_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                if self.raw_buffer.is_empty() { ui.label("No table loaded."); return; }
                if let Some((off, _)) = mpt.debug_overrides {
                    let mut mask = u32::from_le_bytes([
                        self.raw_buffer[off], self.raw_buffer[off + 1],
                        self.raw_buffer[off + 2], self.raw_buffer[off + 3],
                    ]);
                    let mut changed = false;
                    ui.columns(2, |cols| {
                        for (bit, name) in DPM_OVERRIDE_LEFT {
                            let mut en = (mask & (1 << bit)) != 0;
                            if crate::ui_theme::green_checkbox(&mut cols[0], &mut en, name).changed() {
                                if en { mask |= 1 << bit; } else { mask &= !(1 << bit); }
                                changed = true;
                            }
                        }
                        for (bit, name) in DPM_OVERRIDE_RIGHT {
                            let mut en = (mask & (1 << bit)) != 0;
                            if crate::ui_theme::green_checkbox(&mut cols[1], &mut en, name).changed() {
                                if en { mask |= 1 << bit; } else { mask &= !(1 << bit); }
                                if bit == 13 { self.smu_features[22] = !en; }
                                changed = true;
                            }
                        }
                    });
                    if changed {
                        self.raw_buffer[off..off + 4].copy_from_slice(&mask.to_le_bytes());
                        self.sync_fields_to_buffer();
                        self.sync_raw_to_app_fields();
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.small(format!(
                            "DebugOverrides @ 0x{:03X} = 0x{:08X}  |  SMU VCN_PG (Bit 22): {}",
                            off, mask, if self.smu_features[22] { "ON" } else { "OFF" }
                        ));
                        if !self.baseline_buffer.is_empty() && off + 4 <= self.baseline_buffer.len() {
                            let base_mask = u32::from_le_bytes([
                                self.baseline_buffer[off], self.baseline_buffer[off + 1],
                                self.baseline_buffer[off + 2], self.baseline_buffer[off + 3],
                            ]);
                            if mask != base_mask && ui.small_button("Reset").clicked() {
                                self.raw_buffer[off..off + 4].copy_from_slice(&base_mask.to_le_bytes());
                                self.smu_features[22] = (base_mask & (1 << 13)) == 0;
                                self.sync_fields_to_buffer();
                                self.sync_raw_to_app_fields();
                            }
                        }
                    });
                } else {
                    ui.weak(format!("Debug DPM Overrides bitmask is not present in {} ({}).", arch.label(), arch.smu_generation()));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_sized([76.0, 24.0], egui::Button::new("OK")).clicked() { open = false; }
                    });
                });
            });
        if !win_open { open = false; }
        ctx.data_mut(|d| d.insert_temp(id, open));
    }
}
