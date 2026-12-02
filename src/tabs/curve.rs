use eframe::egui;
use crate::{PowerPlayApp, dec_box, float_box};

impl PowerPlayApp {
    pub fn draw_curve_tab(&mut self, ui: &mut egui::Ui) {
        use crate::card_layout::*;

        let arch = crate::ppt_arch::PptArch::detect(&self.raw_buffer);
        if arch.is_gcn_subtable() {
            draw_card(ui, &format!("{} — DPM & Thermal Architecture", arch.label()), |ui| {
                ui.colored_label(
                    egui::Color32::from_rgb(235, 190, 95),
                    "Polaris (0x07) & Vega 10 (0x08) use discrete SCLK/MCLK DPM dependency tables (Frequency & Power tabs) and GCN Fan sub-tables (Fan tab) instead of SMU 11/13 quadratic V/F curves or 5-point fan curves.",
                );
            });
            if self.is_card_usable(crate::ppt_arch::PptCard::ThermalLimits) {
                ui.add_space(8.0);
                draw_card(ui, "Thermal Limits (Vega 10 HardLimit Sub-Table)", |ui| {
                    kv_row_1(ui, "Hotspot Temp Limit (°C)", "HardLimit + 0x15 (0x048)", &mut self.temp_limits[0], 76.0);
                });
            }
            return;
        }
        let is_rdna2 = arch.supports_card(crate::ppt_arch::PptCard::ThermalVmin);

        two_col_cards_adaptive(ui, "crv_cols", true, true, |ui| {
            draw_card(ui, "Voltage Curve (VID)", |ui| {
                if !arch.has_static_vid_coeffs() {
                    ui.colored_label(
                        egui::Color32::from_rgb(235, 190, 95),
                        "This architecture uses AVFS per-die fused V/F curves instead of static quadratic (a, b, c) coefficients.",
                    );
                } else {
                    let w2 = dynamic_box_w(ui, 76.0, 2);
                    kv_header_2(ui, "GFX", "Soc", 76.0);
                    for (lbl, tag, pair) in [
                        ("Coeff a", "curve_a (0x74E)", &mut self.static_volt_a),
                        ("Coeff b", "curve_b (0x752)", &mut self.static_volt_b),
                        ("Coeff c", "curve_c (0x756)", &mut self.static_volt_c),
                    ] {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(egui::Id::new("cur_field_info"), (lbl.to_string(), tag.to_string()));
                                d.insert_temp(egui::Id::new("cur_box_idx"), 0usize);
                            });
                            float_box(ui, &mut pair[0], w2);
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cur_box_idx"), 1usize));
                            float_box(ui, &mut pair[1], w2);
                            ui.add_space(2.0);
                            label_with_var(ui, lbl, tag);
                        });
                    }
                }
            });
            draw_card(ui, "Voltage Offset", |ui| {
                if !arch.has_static_vid_coeffs() {
                    ui.colored_label(
                        egui::Color32::from_rgb(160, 175, 195),
                        "Use Power -> GFX / Soc Vmin & Vmax (0x3B4..0x3BC) to adjust RDNA 3 voltage bounds.",
                    );
                } else {
                    let w2 = dynamic_box_w(ui, 76.0, 2);
                    kv_header_2(ui, "GFX", "Soc", 76.0);
                    for (lbl, tag, pair) in [
                        ("Coeff a", "off_a (0x7AA)", &mut self.static_off_a),
                        ("Coeff b", "off_b (0x7AE)", &mut self.static_off_b),
                        ("Coeff c", "off_c (0x7B2)", &mut self.static_off_c),
                    ] {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(egui::Id::new("cur_field_info"), (lbl.to_string(), tag.to_string()));
                                d.insert_temp(egui::Id::new("cur_box_idx"), 0usize);
                            });
                            float_box(ui, &mut pair[0], w2);
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cur_box_idx"), 1usize));
                            float_box(ui, &mut pair[1], w2);
                            ui.add_space(2.0);
                            label_with_var(ui, lbl, tag);
                        });
                    }
                }
            });
        }, |ui| {
            draw_card(ui, "Thermal Limits", |ui| {
                let max_temps = arch.effective_temp_entries(&self.raw_buffer).min(9);
                let tl_base = arch.temp_limit_base_offset(&self.raw_buffer).unwrap_or(0x372);
                let names = ["Edge", "Hotspot", "Memory", "VR GFX", "VR Mem0", "VR Mem1", "VR Soc", "Liquid0", "Liquid1"];
                for (i, lbl) in names.iter().take(max_temps).enumerate() {
                    let tag = format!("temp_limit[{}] (0x{:03X})", i, tl_base + i * 2);
                    kv_row_1(ui, lbl, &tag, &mut self.temp_limits[i], 76.0);
                }
                if self.temp_limits.iter().take(max_temps).any(|&t| t == 0) {
                    ui.small("0 °C = thermal sensor channel disabled in VBIOS");
                }
            });
            if is_rdna2 {
                draw_card(ui, "DcBtc & DcTol (mV)", |ui| {
                    let w2 = dynamic_box_w(ui, 76.0, 2);
                    kv_header_2(ui, "GFX", "Soc", 76.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.allocate_ui_with_layout(egui::vec2(w2, 20.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                            crate::ui_theme::green_checkbox(ui, &mut self.dcbtc_gfx_en, "");
                        });
                        ui.allocate_ui_with_layout(egui::vec2(w2, 20.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                            crate::ui_theme::green_checkbox(ui, &mut self.dcbtc_soc_en, "");
                        });
                        ui.add_space(2.0);
                        label_with_var(ui, "DcBtc Enable", "dcbtc_en (0x7C6)");
                    });
                    for (lbl, tag, pair) in [
                        ("DcBtc Min", "dcbtc_min (0x7CA)", &mut self.dcbtc_min),
                        ("DcBtc Max", "dcbtc_max (0x7CE)", &mut self.dcbtc_max),
                        ("DcBtc GB", "dcbtc_gb (0x7D2)", &mut self.dcbtc_gb),
                    ] {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(egui::Id::new("cur_field_info"), (lbl.to_string(), tag.to_string()));
                                d.insert_temp(egui::Id::new("cur_box_idx"), 0usize);
                            });
                            dec_box(ui, &mut pair[0], w2);
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cur_box_idx"), 1usize));
                            dec_box(ui, &mut pair[1], w2);
                            ui.add_space(2.0);
                            label_with_var(ui, lbl, tag);
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(egui::Id::new("cur_field_info"), ("DcTol".to_string(), "dctol (0x7C2)".to_string()));
                            d.insert_temp(egui::Id::new("cur_box_idx"), 0usize);
                        });
                        dec_box(ui, &mut self.dctol[0], w2);
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cur_box_idx"), 1usize));
                        dec_box(ui, &mut self.dctol[1], w2);
                        ui.add_space(2.0);
                        label_with_var(ui, "DcTol", "dctol (0x7C2)");
                    });
                });
            }
        });
    
        crate::card_layout::draw_card(ui, "Interactive V/F Curve (Drag Fmin/Vmin & Fmax/Vmax)", |ui| {
            if self.raw_buffer.is_empty() { ui.disable(); }
            self.draw_vf_curve_plot(ui);
        });
}
}
