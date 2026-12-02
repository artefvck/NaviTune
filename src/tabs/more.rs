pub use crate::tabs::log::DebugSubTab;
use crate::card_layout::draw_card;
use crate::ppt_arch::PptArch;
use crate::PowerPlayApp;
use eframe::egui;

#[derive(PartialEq, Clone, Copy, Default)]
pub enum MoreSubTab {
    #[default]
    PowerThrottler,
    SafeTune,
    Advance,
}

impl PowerPlayApp {
    pub(crate) fn sync_raw_to_app_fields(&mut self) {
        if self.raw_buffer.is_empty() { return; }
        let saved_base = self.baseline_buffer.clone();
        let saved_gen = self.baseline_gen;
        let saved_status = self.status_msg.clone();
        let label = self.loaded_file.as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "MorePowerTool Sync".to_string());
        self.apply_ppt_bytes(self.raw_buffer.clone(), &label);
        self.baseline_buffer = saved_base;
        self.baseline_gen = saved_gen;
        self.status_msg = saved_status;
    }

    pub fn render_debug_more(&mut self, ui: &mut egui::Ui) {
        let sub_id = egui::Id::new("more_active_subtab");
        let mut sub = ui.ctx().data(|d| d.get_temp::<MoreSubTab>(sub_id).unwrap_or_default());

        ui.horizontal(|ui| {
            ui.selectable_value(&mut sub, MoreSubTab::PowerThrottler, "1. More (MPT)");
            ui.selectable_value(&mut sub, MoreSubTab::SafeTune, "2. Safe Tune");
            ui.selectable_value(&mut sub, MoreSubTab::Advance, "3. Advance");
        });
        ui.ctx().data_mut(|d| d.insert_temp(sub_id, sub));
        ui.separator();

        match sub {
            MoreSubTab::PowerThrottler => {
                self.render_more_power_settings_card(ui);
                let arch = PptArch::detect(&self.raw_buffer);
                let mpt = arch.mpt_layout(&self.raw_buffer);
                draw_card(ui, "More Curve", |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(dfll) = mpt.dfll_curve {
                            let mdl = match self.raw_buffer[dfll.dfll_model_off] {
                                0 => "PerPart piece-wise linear",
                                1 => "piece-wise linear",
                                2 => "quadratic",
                                3 => "fused piece-wise",
                                m => if m > 3 { "custom" } else { "unknown" },
                            };
                            let src = if self.raw_buffer[dfll.gfxclk_source_off] == 0 { "DFLL" } else { "PLL" };
                            let avfs_on = self.static_off_a[0].abs() > 1e-7 || self.static_off_b[0].abs() > 1e-7 || self.static_off_c[0].abs() > 1e-7
                                || self.static_off_a[1].abs() > 1e-7 || self.static_off_b[1].abs() > 1e-7 || self.static_off_c[1].abs() > 1e-7;
                            ui.small(format!("Model: {}  |  Src: {}  |  AVFS Off: {}", mdl, src, if avfs_on { "Active" } else { "0" }));
                        } else {
                            ui.small(format!("{} ({}) · AVFS Off GFX a={:.4}, Soc a={:.4}", arch.label(), arch.smu_generation(), self.static_off_a[0], self.static_off_a[1]));
                        }
                        ui.add_space(4.0);
                        let id = egui::Id::new("mpt_modal_curve_open");
                        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
                        if ui.add_sized([180.0, 28.0], egui::Button::new("Curve Settings")).clicked() {
                            open = !open;
                            ui.ctx().data_mut(|d| d.insert_temp(id, open));
                        }
                    });
                });
                self.render_more_throttler_card(ui);
                draw_card(ui, "Debug Overrides", |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some((off, valid_bits)) = mpt.debug_overrides {
                            let mask = u32::from_le_bytes([
                                self.raw_buffer[off], self.raw_buffer[off + 1],
                                self.raw_buffer[off + 2], self.raw_buffer[off + 3],
                            ]);
                            let active = (mask & valid_bits).count_ones();
                            ui.small(format!("Active: {} / 15  |  Mask: 0x{:08X}", active, mask));
                        } else {
                            ui.small(format!("Not present in {} ({})", arch.label(), arch.smu_generation()));
                        }
                        ui.add_space(4.0);
                        let id = egui::Id::new("mpt_modal_dpm_open");
                        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
                        if ui.add_sized([180.0, 28.0], egui::Button::new("DPM Overrides")).clicked() {
                            open = !open;
                            ui.ctx().data_mut(|d| d.insert_temp(id, open));
                        }
                    });
                });
                self.render_mpt_power_modal(ui.ctx());
                self.render_mpt_curve_modal(ui.ctx());
                self.render_mpt_throttler_modal(ui.ctx());
                self.render_mpt_dpm_overrides_modal(ui.ctx());
            }
            MoreSubTab::SafeTune => self.draw_safe_tune_tab(ui),
            MoreSubTab::Advance => self.draw_advance(ui),
        }
    }
    pub(crate) fn render_mpt_curve_modal(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new("mpt_modal_curve_open");
        let mut open = ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        if !open { return; }
        let mut win_open = true;
        let arch = PptArch::detect(&self.raw_buffer);
        let mpt = arch.mpt_layout(&self.raw_buffer);
        egui::Window::new(format!("More Curve Settings ({} · {})", arch.label(), arch.smu_generation()))
            .open(&mut win_open)
            .collapsible(false)
            .resizable(true)
            .default_size([960.0, 590.0])
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                if self.raw_buffer.is_empty() { ui.label("No table loaded."); return; }
                let Some(dfll) = mpt.dfll_curve else {
                    if let Some(leg) = mpt.legacy_curve {
                        let read_u16 = |buf: &[u8], o: usize| -> i32 {
                            if o + 2 <= buf.len() { u16::from_le_bytes([buf[o], buf[o + 1]]) as i32 } else { 0 }
                        };
                        let read_i16 = |buf: &[u8], o: usize| -> i32 {
                            if o + 2 <= buf.len() { i16::from_le_bytes([buf[o], buf[o + 1]]) as i32 } else { 0 }
                        };
                        let write_u16 = |buf: &mut Vec<u8>, o: usize, v: i32| {
                            if o + 2 <= buf.len() { buf[o..o + 2].copy_from_slice(&(v.clamp(0, 65535) as u16).to_le_bytes()); }
                        };
                        let write_i16 = |buf: &mut Vec<u8>, o: usize, v: i32| {
                            if o + 2 <= buf.len() { buf[o..o + 2].copy_from_slice(&(v.clamp(-32768, 32767) as i16).to_le_bytes()); }
                        };
                        let mut leg_dirty = false;
                        ui.columns(2, |cols| {
                            draw_card(&mut cols[0], "Load Line & ULV Parameters", |ui| {
                                if let Some(off) = leg.load_line_gfx_off {
                                    let mut v = read_u16(&self.raw_buffer, off);
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([80.0, 20.0], egui::DragValue::new(&mut v).range(0..=10000)).changed() {
                                            write_u16(&mut self.raw_buffer, off, v); leg_dirty = true;
                                        }
                                        ui.label("LoadLineSlope GFX").on_hover_text(format!("0x{:03X}", off));
                                    });
                                }
                                if let Some(off) = leg.load_line_soc_off {
                                    let mut v = read_u16(&self.raw_buffer, off);
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([80.0, 20.0], egui::DragValue::new(&mut v).range(0..=10000)).changed() {
                                            write_u16(&mut self.raw_buffer, off, v); leg_dirty = true;
                                        }
                                        ui.label("LoadLineSlope Soc").on_hover_text(format!("0x{:03X}", off));
                                    });
                                }
                                if let Some(off) = leg.ulv_offset_gfx_off {
                                    let mut mv = read_i16(&self.raw_buffer, off) / 4;
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([80.0, 20.0], egui::DragValue::new(&mut mv).range(-500..=500)).changed() {
                                            write_i16(&mut self.raw_buffer, off, mv * 4); leg_dirty = true;
                                        }
                                        ui.label("ULV Offset GFX (mV)").on_hover_text(format!("0x{:03X}", off));
                                    });
                                }
                                if let Some(off) = leg.ulv_offset_soc_off {
                                    let mut mv = read_i16(&self.raw_buffer, off) / 4;
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([80.0, 20.0], egui::DragValue::new(&mut mv).range(-500..=500)).changed() {
                                            write_i16(&mut self.raw_buffer, off, mv * 4); leg_dirty = true;
                                        }
                                        ui.label("ULV Offset Soc (mV)").on_hover_text(format!("0x{:03X}", off));
                                    });
                                }
                                if let Some(off) = leg.ulv_vmin_gfx_off {
                                    let mut mv = read_u16(&self.raw_buffer, off) / 4;
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([80.0, 20.0], egui::DragValue::new(&mut mv).range(0..=1500)).changed() {
                                            write_u16(&mut self.raw_buffer, off, mv * 4); leg_dirty = true;
                                        }
                                        ui.label("ULV Vmin GFX (mV)").on_hover_text(format!("0x{:03X}", off));
                                    });
                                }
                                if let Some(off) = leg.ulv_vmin_soc_off {
                                    let mut mv = read_u16(&self.raw_buffer, off) / 4;
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([80.0, 20.0], egui::DragValue::new(&mut mv).range(0..=1500)).changed() {
                                            write_u16(&mut self.raw_buffer, off, mv * 4); leg_dirty = true;
                                        }
                                        ui.label("ULV Vmin Soc (mV)").on_hover_text(format!("0x{:03X}", off));
                                    });
                                }
                                if let Some(off) = leg.gcn_ulv_offset_off {
                                    let mut mv = read_u16(&self.raw_buffer, off);
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([80.0, 20.0], egui::DragValue::new(&mut mv).range(0..=500)).changed() {
                                            write_u16(&mut self.raw_buffer, off, mv); leg_dirty = true;
                                        }
                                        ui.label("ULV Voltage Offset (mV)").on_hover_text(format!("0x{:03X}", off));
                                    });
                                }
                            });
                            draw_card(&mut cols[1], "AVFS Static Offset (GHz->V)", |ui| {
                                if arch.has_vid_and_voltage_offset() {
                                    let mut avfs_chg = false;
                                    egui::Grid::new("mpt_leg_avfs_grid").spacing([8.0, 4.0]).show(ui, |ui| {
                                        ui.strong("GFX"); ui.strong("Soc"); ui.end_row();
                                        for (lbl, arr) in [("a", &mut self.static_off_a), ("b", &mut self.static_off_b), ("c", &mut self.static_off_c)] {
                                            for v_ref in arr.iter_mut() {
                                                ui.horizontal(|ui| {
                                                    if ui.add_sized([80.0, 19.0], egui::DragValue::new(v_ref).speed(0.001).fixed_decimals(6)).changed() {
                                                        avfs_chg = true;
                                                    }
                                                    ui.label(lbl);
                                                });
                                            }
                                            ui.end_row();
                                        }
                                    });
                                    if avfs_chg { self.sync_fields_to_buffer(); }
                                } else {
                                    ui.weak(format!("Not present in {} ({}).", arch.label(), arch.smu_generation()));
                                }
                            });
                        });
                        if leg_dirty { self.sync_raw_to_app_fields(); }
                    } else {
                        ui.weak(format!("No extended curve parameters in {} ({}).", arch.label(), arch.smu_generation()));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized([76.0, 24.0], egui::Button::new("OK")).clicked() { open = false; }
                        });
                    });
                    return;
                };

                let read_f32 = |buf: &[u8], o: usize| -> f64 {
                    f32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]) as f64
                };
                let mut curve_raw_dirty = false;
                let write_f32 = |buf: &mut Vec<u8>, o: usize, v: f64| {
                    buf[o..o + 4].copy_from_slice(&(v as f32).to_le_bytes());
                };
                let read_u16 = |buf: &[u8], o: usize| -> i32 {
                    u16::from_le_bytes([buf[o], buf[o + 1]]) as i32
                };
                let write_u16 = |buf: &mut Vec<u8>, o: usize, v: i32| {
                    buf[o..o + 2].copy_from_slice(&(v.clamp(0, 65535) as u16).to_le_bytes());
                };

                egui::ScrollArea::vertical().max_height(490.0).show(ui, |ui| {
                    ui.columns(2, |cols| {
                        draw_card(&mut cols[0], "PerPartDroopModelGfxDfll (GHz->V)", |ui| {
                            egui::Grid::new("mpt_perpart_grid").spacing([6.0, 4.0]).show(ui, |ui| {
                                for row in 0..2 {
                                    for c_idx in 0..3 {
                                        let bin = row * 3 + c_idx;
                                        if bin < 5 { ui.strong(format!("Bin {}", bin + 1)); } else { ui.label(""); }
                                    }
                                    ui.end_row();
                                    for (coeff_i, suffix) in [(0usize, "a"), (1, "b"), (2, "c")] {
                                        for c_idx in 0..3 {
                                            let bin = row * 3 + c_idx;
                                            if bin < 5 {
                                                let off = dfll.droop_model_base + bin * 12 + coeff_i * 4;
                                                let mut val = read_f32(&self.raw_buffer, off);
                                                ui.horizontal(|ui| {
                                                    if ui.add_sized([74.0, 19.0], egui::DragValue::new(&mut val).speed(0.001).fixed_decimals(6)).changed() {
                                                        write_f32(&mut self.raw_buffer, off, val); curve_raw_dirty = true;
                                                    }
                                                    ui.label(suffix).on_hover_text(format!("PerPartDroop[{}].{} @ 0x{:03X}", bin, suffix, off));
                                                });
                                            } else { ui.label(""); }
                                        }
                                        ui.end_row();
                                    }
                                }
                            });
                        });

                        draw_card(&mut cols[0], "BtcGb Override (GHz->V)", |ui| {
                            egui::Grid::new("mpt_btcgb_grid").spacing([4.0, 4.0]).show(ui, |ui| {
                                ui.strong("dBtcGbGfxPll").on_hover_text(format!("dBtcGbGfxPll (0x{:03X})", dfll.dbtc_gb_bases[0]));
                                ui.strong("dBtcGbGfxDfll").on_hover_text(format!("dBtcGbGfxDfll (0x{:03X})", dfll.dbtc_gb_bases[1]));
                                ui.strong("dBtcGbSoc").on_hover_text(format!("dBtcGbSoc (0x{:03X})", dfll.dbtc_gb_bases[2]));
                                ui.end_row();
                                for (coeff_i, suffix) in [(0usize, "a"), (1, "b"), (2, "c")] {
                                    for base in dfll.dbtc_gb_bases {
                                        let off = base + coeff_i * 4;
                                        let mut val = read_f32(&self.raw_buffer, off);
                                        ui.horizontal(|ui| {
                                            if ui.add_sized([66.0, 19.0], egui::DragValue::new(&mut val).speed(0.001).fixed_decimals(6)).changed() {
                                                write_f32(&mut self.raw_buffer, off, val); curve_raw_dirty = true;
                                            }
                                            ui.label(suffix).on_hover_text(format!("0x{:03X}", off));
                                        });
                                    }
                                    ui.end_row();
                                }
                            });
                        });
                        draw_card(&mut cols[0], "VC BTC parameters (mV / GHz->V)", |ui| {
                            egui::Grid::new("mpt_vcbtc_grid").spacing([8.0, 4.0]).show(ui, |ui| {
                                let mut vc_en = self.raw_buffer[dfll.vc_btc_en_off] != 0;
                                if crate::ui_theme::green_checkbox(ui, &mut vc_en, "Enabled").changed() {
                                    self.raw_buffer[dfll.vc_btc_en_off] = u8::from(vc_en); curve_raw_dirty = true;
                                }
                                let mut psm_a = read_f32(&self.raw_buffer, dfll.vc_btc_psm_a_off);
                                ui.horizontal(|ui| {
                                    if ui.add_sized([76.0, 19.0], egui::DragValue::new(&mut psm_a).speed(0.01).fixed_decimals(6)).changed() {
                                        write_f32(&mut self.raw_buffer, dfll.vc_btc_psm_a_off, psm_a); curve_raw_dirty = true;
                                    }
                                    ui.label("PsmA").on_hover_text(format!("0x{:03X}", dfll.vc_btc_psm_a_off));
                                });
                                ui.end_row();
                                let mut vmin_t0 = read_u16(&self.raw_buffer, dfll.vc_btc_vmin_t0_off) as f64 / 4.0;
                                ui.horizontal(|ui| {
                                    if ui.add_sized([64.0, 19.0], egui::DragValue::new(&mut vmin_t0).range(0.0..=1500.0).speed(0.25).fixed_decimals(2)).changed() {
                                        write_u16(&mut self.raw_buffer, dfll.vc_btc_vmin_t0_off, (vmin_t0 * 4.0).round() as i32); curve_raw_dirty = true;
                                    }
                                    ui.label("VminT0").on_hover_text(format!("0x{:03X} (mV * 4)", dfll.vc_btc_vmin_t0_off));
                                });
                                let mut psm_b = read_f32(&self.raw_buffer, dfll.vc_btc_psm_b_off);
                                ui.horizontal(|ui| {
                                    if ui.add_sized([76.0, 19.0], egui::DragValue::new(&mut psm_b).speed(0.001).fixed_decimals(6)).changed() {
                                        write_f32(&mut self.raw_buffer, dfll.vc_btc_psm_b_off, psm_b); curve_raw_dirty = true;
                                    }
                                    ui.label("PsmB").on_hover_text(format!("0x{:03X}", dfll.vc_btc_psm_b_off));
                                });
                                ui.end_row();
                                let mut fix_aging = read_u16(&self.raw_buffer, dfll.vc_btc_aging_off) as f64 / 4.0;
                                ui.horizontal(|ui| {
                                    if ui.add_sized([64.0, 19.0], egui::DragValue::new(&mut fix_aging).range(0.0..=500.0).speed(0.25).fixed_decimals(2)).changed() {
                                        write_u16(&mut self.raw_buffer, dfll.vc_btc_aging_off, (fix_aging * 4.0).round() as i32); curve_raw_dirty = true;
                                    }
                                    ui.label("FixedVminAgingOffset").on_hover_text(format!("0x{:03X} (mV * 4)", dfll.vc_btc_aging_off));
                                });
                                let mut vmin_a = read_f32(&self.raw_buffer, dfll.vc_btc_vmin_a_off);
                                ui.horizontal(|ui| {
                                    if ui.add_sized([76.0, 19.0], egui::DragValue::new(&mut vmin_a).speed(0.05).fixed_decimals(6)).changed() {
                                        write_f32(&mut self.raw_buffer, dfll.vc_btc_vmin_a_off, vmin_a); curve_raw_dirty = true;
                                    }
                                    ui.label("VminA").on_hover_text(format!("0x{:03X}", dfll.vc_btc_vmin_a_off));
                                });
                                ui.end_row();
                                let mut deg_gb = read_u16(&self.raw_buffer, dfll.vc_btc_deg_gb_off) as f64 / 4.0;
                                ui.horizontal(|ui| {
                                    if ui.add_sized([64.0, 19.0], egui::DragValue::new(&mut deg_gb).range(0.0..=500.0).speed(0.25).fixed_decimals(2)).changed() {
                                        write_u16(&mut self.raw_buffer, dfll.vc_btc_deg_gb_off, (deg_gb * 4.0).round() as i32); curve_raw_dirty = true;
                                    }
                                    ui.label("Vmin2PsmDegrationGb").on_hover_text(format!("0x{:03X} (mV * 4)", dfll.vc_btc_deg_gb_off));
                                });
                                let mut vmin_b = read_f32(&self.raw_buffer, dfll.vc_btc_vmin_b_off);
                                ui.horizontal(|ui| {
                                    if ui.add_sized([76.0, 19.0], egui::DragValue::new(&mut vmin_b).speed(0.001).fixed_decimals(6)).changed() {
                                        write_f32(&mut self.raw_buffer, dfll.vc_btc_vmin_b_off, vmin_b); curve_raw_dirty = true;
                                    }
                                    ui.label("VminB").on_hover_text(format!("0x{:03X}", dfll.vc_btc_vmin_b_off));
                                });
                                ui.end_row();
                            });
                        });
                        draw_card(&mut cols[1], "PerPartDroopVsetGfxDfll (mV)", |ui| {
                            egui::Grid::new("mpt_vset_grid").spacing([8.0, 4.0]).show(ui, |ui| {
                                for i in 0..5 {
                                    let off = dfll.droop_vset_base + i * 2;
                                    let mut mv = read_u16(&self.raw_buffer, off) / 4;
                                    ui.horizontal(|ui| {
                                        if ui.add_sized([64.0, 19.0], egui::DragValue::new(&mut mv).range(0..=1600)).changed() {
                                            write_u16(&mut self.raw_buffer, off, mv * 4); curve_raw_dirty = true;
                                        }
                                        ui.label(format!("{}", i + 1)).on_hover_text(format!("0x{:03X} (mV * 4)", off));
                                    });
                                    if i == 2 { ui.end_row(); }
                                }
                            });
                        });

                        draw_card(&mut cols[1], "AVFS Override (GHz->V)", |ui| {
                            let gfx_nonzero = self.static_off_a[0].abs() > 1e-7 || self.static_off_b[0].abs() > 1e-7 || self.static_off_c[0].abs() > 1e-7;
                            let soc_nonzero = self.static_off_a[1].abs() > 1e-7 || self.static_off_b[1].abs() > 1e-7 || self.static_off_c[1].abs() > 1e-7;
                            let id_g = egui::Id::new(("mpt_avfs_gfx_en", self.baseline_gen));
                            let id_s = egui::Id::new(("mpt_avfs_soc_en", self.baseline_gen));
                            let mut gfx_en = ui.ctx().data(|d| d.get_temp::<bool>(id_g).unwrap_or(false)) || gfx_nonzero;
                            let mut soc_en = ui.ctx().data(|d| d.get_temp::<bool>(id_s).unwrap_or(false)) || soc_nonzero;
                            egui::Grid::new("mpt_avfs_ovr_grid").spacing([10.0, 4.0]).show(ui, |ui| {
                                if crate::ui_theme::green_checkbox(ui, &mut gfx_en, "GFX").changed() {
                                    ui.ctx().data_mut(|d| d.insert_temp(id_g, gfx_en));
                                    if !gfx_en {
                                        self.static_off_a[0] = 0.0; self.static_off_b[0] = 0.0; self.static_off_c[0] = 0.0;
                                        self.sync_fields_to_buffer();
                                    }
                                }
                                if crate::ui_theme::green_checkbox(ui, &mut soc_en, "Soc").changed() {
                                    ui.ctx().data_mut(|d| d.insert_temp(id_s, soc_en));
                                    if !soc_en {
                                        self.static_off_a[1] = 0.0; self.static_off_b[1] = 0.0; self.static_off_c[1] = 0.0;
                                        self.sync_fields_to_buffer();
                                    }
                                }
                                ui.end_row();
                                let mut avfs_changed = false;
                                for (lbl, arr) in [("a", &mut self.static_off_a), ("b", &mut self.static_off_b), ("c", &mut self.static_off_c)] {
                                    for (dom_i, v_ref) in arr.iter_mut().enumerate() {
                                        let dom_en = if dom_i == 0 { gfx_en } else { soc_en };
                                        ui.horizontal(|ui| {
                                            if ui.add_enabled(dom_en, egui::DragValue::new(v_ref).speed(0.001).fixed_decimals(6)).on_hover_text("GHz -> V").changed() {
                                                avfs_changed = true;
                                            }
                                            ui.label(lbl);
                                        });
                                    }
                                    ui.end_row();
                                }
                                if avfs_changed { self.sync_fields_to_buffer(); }
                            });
                        });

                        draw_card(&mut cols[1], "AgingGb Override (GHz->V)", |ui| {
                            egui::Grid::new("mpt_aging_grid").spacing([10.0, 4.0]).show(ui, |ui| {
                                ui.strong("GFX"); ui.strong("Soc"); ui.end_row();
                                for (row_i, suffix) in [(0usize, "m"), (1, "b")] {
                                    for base in dfll.aging_gb_bases {
                                        let off = base + row_i * 4;
                                        let mut v = read_f32(&self.raw_buffer, off);
                                        ui.horizontal(|ui| {
                                            if ui.add_sized([80.0, 19.0], egui::DragValue::new(&mut v).speed(0.001).fixed_decimals(6)).changed() {
                                                write_f32(&mut self.raw_buffer, off, v); curve_raw_dirty = true;
                                            }
                                            ui.label(suffix).on_hover_text(format!("0x{:03X}", off));
                                        });
                                    }
                                    ui.end_row();
                                }
                            });
                        });

                        cols[1].columns(2, |sub_c| {
                            draw_card(&mut sub_c[0], "BtcGbGfx DFLL Model", |ui| {
                                let mut mode = self.raw_buffer[dfll.dfll_model_off];
                                for (val, lbl) in [
                                    (0u8, "PerPart piece-wise linear"),
                                    (1, "piece-wise linear"),
                                    (2, "quadratic"),
                                    (3, "fused piece-wise"),
                                ] {
                                    if ui.radio_value(&mut mode, val, lbl).changed() {
                                        self.raw_buffer[dfll.dfll_model_off] = mode; curve_raw_dirty = true;
                                    }
                                }
                            });
                            draw_card(&mut sub_c[1], "GfxclkSource", |ui| {
                                let mut src = self.raw_buffer[dfll.gfxclk_source_off];
                                for (val, lbl) in [(0u8, "DFLL"), (1, "PLL")] {
                                    if ui.radio_value(&mut src, val, lbl).changed() {
                                        self.raw_buffer[dfll.gfxclk_source_off] = src; curve_raw_dirty = true;
                                    }
                                }
                            });
                        });
                    });
                });

                if curve_raw_dirty { self.sync_raw_to_app_fields(); }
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
