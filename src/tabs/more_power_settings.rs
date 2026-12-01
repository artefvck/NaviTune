use crate::card_layout::draw_card;
use crate::ppt_arch::PptArch;
use crate::PowerPlayApp;
use eframe::egui;

impl PowerPlayApp {
    pub(crate) fn render_more_power_settings_card(&mut self, ui: &mut egui::Ui) {
        draw_card(ui, "More Power Limits", |ui| {
            ui.vertical_centered(|ui| {
                let id = egui::Id::new("mpt_modal_power_open");
                let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
                if ui.add_sized([180.0, 28.0], egui::Button::new("Power Settings")).clicked() {
                    open = !open;
                    ui.ctx().data_mut(|d| d.insert_temp(id, open));
                }
            });
        });
    }

    pub(crate) fn render_mpt_power_modal(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new("mpt_modal_power_open");
        let mut open = ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        if !open { return; }
        let mut win_open = true;
        let arch = PptArch::detect(&self.raw_buffer);
        egui::Window::new("More Power Limit Settings")
            .open(&mut win_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                if self.raw_buffer.is_empty() {
                    ui.label("No table loaded.");
                    return;
                }
                let (ppt_base, tau_base, tdc_base, tdc_tau_base, has_4ppt) = match arch {
                    PptArch::Rdna2 => (Some(0x32Eusize), Some(0x336usize), Some(0x34Eusize), Some(0x352usize), true),
                    PptArch::Rdna3 => (Some(0x350usize), None, Some(0x366usize), None, false),
                    PptArch::Rdna1 if self.raw_buffer.len() >= 1924 => (Some(0x0B7usize), Some(0x0BFusize), Some(0x0D7usize), Some(0x0DBusize), true),
                    PptArch::Rdna1 => (Some(0x1E2 + 0x00C), Some(0x1E2 + 0x014), Some(0x1E2 + 0x030), None, true),
                    PptArch::Vega20 if self.raw_buffer.len() >= 1924 => (Some(0x11Dusize), Some(0x125usize), Some(0x13Dusize), Some(0x141usize), true),
                    _ => (None, None, None, None, false),
                };

                let read_u16 = |buf: &[u8], off: usize| -> i32 {
                    if off + 2 <= buf.len() { u16::from_le_bytes([buf[off], buf[off + 1]]) as i32 } else { 0 }
                };
                let write_u16 = |buf: &mut Vec<u8>, off: usize, val: i32| {
                    if off + 2 <= buf.len() {
                        buf[off..off + 2].copy_from_slice(&(val.clamp(0, 65535) as u16).to_le_bytes());
                    }
                };

                ui.columns(2, |cols| {
                    draw_card(&mut cols[0], "Power Limits (W)", |ui| {
                        if let Some(pb) = ppt_base {
                            let count = if has_4ppt { 4 } else { 2 };
                            for i in 0..count {
                                let off = pb + i * 2;
                                let mut v = if i == 0 { self.power_limit_w } else { read_u16(&self.raw_buffer, off) };
                                ui.horizontal(|ui| {
                                    if ui.add_sized([82.0, 20.0], egui::DragValue::new(&mut v).range(0..=1500)).changed() {
                                        if i == 0 {
                                            self.power_limit_w = v;
                                            self.power_limit_ac[0] = v;
                                            self.sync_fields_to_buffer();
                                        } else {
                                            write_u16(&mut self.raw_buffer, off, v);
                                        }
                                    }
                                    ui.label(format!("PPT{}", i)).on_hover_text(format!("socket_power_limit_ac[{}] @ 0x{:03X}", i, off));
                                });
                            }
                        } else {
                            ui.weak("Not present in this PPTable revision.");
                        }
                    });

                    draw_card(&mut cols[1], "Power Limits Tau (ms)", |ui| {
                        if let Some(tb) = tau_base {
                            for i in 0..4 {
                                let off = tb + i * 2;
                                let mut v = read_u16(&self.raw_buffer, off);
                                ui.horizontal(|ui| {
                                    if ui.add_sized([82.0, 20.0], egui::DragValue::new(&mut v).range(0..=60000)).changed() {
                                        write_u16(&mut self.raw_buffer, off, v);
                                    }
                                    ui.label(format!("PPT{}", i)).on_hover_text(format!("socket_power_limit_ac_tau[{}] @ 0x{:03X}", i, off));
                                });
                            }
                        } else {
                            ui.weak("Not present in this PPTable revision.");
                        }
                    });
                });

                ui.columns(2, |cols| {
                    draw_card(&mut cols[0], "TDC Limits (A)", |ui| {
                        if let Some(tdc_b) = tdc_base {
                            ui.horizontal(|ui| {
                                if ui.add_sized([82.0, 20.0], egui::DragValue::new(&mut self.tdc_gfx).range(0..=1000)).changed() {
                                    self.sync_fields_to_buffer();
                                }
                                ui.label("GFX").on_hover_text(format!("tdc_limit_gfx @ 0x{:03X}", tdc_b));
                            });
                            ui.horizontal(|ui| {
                                if ui.add_sized([82.0, 20.0], egui::DragValue::new(&mut self.tdc_soc).range(0..=1000)).changed() {
                                    self.sync_fields_to_buffer();
                                }
                                ui.label("Soc").on_hover_text(format!("tdc_limit_soc @ 0x{:03X}", tdc_b + 2));
                            });
                        } else {
                            ui.weak("Not present in this PPTable revision.");
                        }
                    });

                    draw_card(&mut cols[1], "TDC Limits Tau (ms)", |ui| {
                        if let Some(tt_b) = tdc_tau_base {
                            for (idx, lbl) in [(0usize, "GFX"), (1, "Soc")] {
                                let off = tt_b + idx * 2;
                                let mut v = read_u16(&self.raw_buffer, off);
                                ui.horizontal(|ui| {
                                    if ui.add_sized([82.0, 20.0], egui::DragValue::new(&mut v).range(0..=60000)).changed() {
                                        write_u16(&mut self.raw_buffer, off, v);
                                    }
                                    ui.label(lbl).on_hover_text(format!("tdc_limit_tau[{}] @ 0x{:03X}", idx, off));
                                });
                            }
                        } else {
                            ui.weak("Not present in this PPTable revision.");
                        }
                    });
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_sized([76.0, 24.0], egui::Button::new("OK")).clicked() {
                            self.sync_fields_to_buffer();
                            open = false;
                        }
                    });
                });
            });
        if !win_open { open = false; }
        ctx.data_mut(|d| d.insert_temp(id, open));
    }
}
