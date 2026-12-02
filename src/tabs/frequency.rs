use eframe::egui;
use crate::PowerPlayApp;

impl PowerPlayApp {
    pub fn draw_frequency_tab(&mut self, ui: &mut egui::Ui) {
        use crate::card_layout::*;

        let arch = crate::ppt_arch::PptArch::detect(&self.raw_buffer);
        if let Some(hint) = arch.gcn_subtable_hint("freq") {
            ui.colored_label(egui::Color32::from_rgb(235, 190, 95), hint);
            ui.add_space(6.0);
        }
        let mut issues: Vec<&'static str> = Vec::new();
        if arch.has_hard_limit_subtable() {
            if self.freq_gfx[1] <= 0 { issues.push("HardLimit GFXCLK Max <= 0 MHz"); }
            if self.mem_dpm_freq.iter().map(|m| m[0]).max().unwrap_or(0) <= 0 { issues.push("HardLimit MCLK Max <= 0 MHz"); }
        } else {
            if self.freq_gfx[0] > self.freq_gfx[1] { issues.push("GFX Min > Max"); }
            if self.freq_soc[0] > self.freq_soc[1] { issues.push("Soc Min > Max"); }
            if self.freq_fclk[0] > self.freq_fclk[1] { issues.push("FCLK Min > Max"); }
        }
        if arch.has_pcie_and_lclk_limits() {
        for i in 1..4 {
            if self.mem_dpm_freq[i][0] > 0 && self.mem_dpm_freq[i][0] < self.mem_dpm_freq[i - 1][0] {
                issues.push("Memory UCLK DPM states not ascending");
                break;
            }
        }
        }
        if self.pcie_gen_speed[0] > self.pcie_gen_speed[1]
            || self.pcie_lane_count[0] > self.pcie_lane_count[1]
            || self.lclk_mhz[0] > self.lclk_mhz[1]
        {
            issues.push("PCIe / LCLK Min > Max");
        }
        if !issues.is_empty() {
            ui.colored_label(egui::Color32::from_rgb(245, 185, 65), format!("Clock Check: {}", issues.join(" | ")));
            ui.add_space(4.0);
        }


        let show_clocklimits = self.is_card_usable(crate::ppt_arch::PptCard::ClockLimits);
        let show_memorydpm = self.is_card_usable(crate::ppt_arch::PptCard::MemoryDpm);
        if !show_clocklimits && !show_memorydpm && !self.is_card_usable(crate::ppt_arch::PptCard::PcieAndLinkClocks) {
            crate::card_layout::draw_arch_note_card(ui, &format!("{} — Clock Architecture", arch.label()), "No standalone clock limit or PCIe link sub-tables are present in this PPTable revision.");
            return;
        }
        let show_pcieandlinkclocks = self.is_card_usable(crate::ppt_arch::PptCard::PcieAndLinkClocks);
        two_col_cards_adaptive(ui, "freq_cols", show_clocklimits, show_memorydpm || show_pcieandlinkclocks, |ui| {
            if show_clocklimits {
                draw_card(ui, arch.card_title(crate::ppt_arch::PptCard::ClockLimits), |ui| {
                    if arch.has_hard_limit_subtable() {
                        kv_row_1(ui, "GFXCLK Max (HardLimit)", "hard_limit_table_offset GFXCLK (MHz)", &mut self.freq_gfx[1], 62.0);
                        if arch == crate::ppt_arch::PptArch::Vega10 {
                            kv_row_1(ui, "SOCCLK Max (HardLimit)", "hard_limit_table_offset SOCCLK (MHz)", &mut self.freq_soc[1], 62.0);
                        }
                    } else {
                        let (gfx_ctag, soc_ctag, fclk_ctag) = arch.clock_limit_offset_labels();
                        kv_header_2(ui, "Min", "Max", 62.0);
                        kv_row_2(ui, "GFX", gfx_ctag, &mut self.freq_gfx, 62.0);
                        kv_row_2(ui, "Soc", soc_ctag, &mut self.freq_soc, 62.0);
                        if arch.has_fclk_domain() {
                            let prev_fclk_max = self.freq_fclk[1];
                            kv_row_2(ui, "FCLK", fclk_ctag, &mut self.freq_fclk, 62.0);
                            if self.freq_fclk[1] != prev_fclk_max {
                                self.fclk_boost_freq = self.freq_fclk[1];
                            }
                        }
                        if arch.has_extended_media_clocks() || self.freq_vclk[1] > 0 || self.freq_dispclk[1] > 0 {
                            ui.add_space(4.0);
                            for (lbl, tag, pair) in [
                                ("VCLK", "freq_vclk", &mut self.freq_vclk),
                                ("DCLK", "freq_dclk", &mut self.freq_dclk),
                                ("DCEFCLK", "freq_dcef", &mut self.freq_dcefclk),
                                ("DISPCLK", "freq_disp", &mut self.freq_dispclk),
                                ("PIXCLK", "freq_pix", &mut self.freq_pixclk),
                                ("PHYCLK", "freq_phy", &mut self.freq_phyclk),
                            ] {
                                kv_row_2(ui, lbl, tag, pair, 62.0);
                            }
                        }
                        if arch.has_extended_media_clocks() {
                            kv_row_2(ui, "DTBCLK", "freq_dtb", &mut self.freq_dtbclk, 62.0);
                        }
                        if arch.has_fclk_domain() {
                            let prev_fclk_boost = self.fclk_boost_freq;
                            kv_row_1(ui, "FCLK Boost", arch.fclk_boost_offset_label(), &mut self.fclk_boost_freq, 62.0);
                            if self.fclk_boost_freq != prev_fclk_boost {
                                self.freq_fclk[1] = self.fclk_boost_freq;
                            }
                        }
                    }
                });
            }
        }, |ui| {
            if show_memorydpm {
                draw_card(ui, arch.card_title(crate::ppt_arch::PptCard::MemoryDpm), |ui| {
                    let uclk_lbl = arch.memory_uclk_offset_label(self.raw_buffer.len());
                    if !arch.has_uclk_dividers() {
                        for (i, freq) in self.mem_dpm_freq.iter_mut().enumerate().take(4) {
                            let active = freq[0] > 0;
                            ui.add_enabled_ui(active, |ui| {
                                kv_row_1(ui, &format!("DPM {} (MHz)", i), &format!("DPM{} · {}", i, uclk_lbl), &mut freq[0], 62.0);
                            }).response.on_disabled_hover_text("Unused DPM state (0 MHz in VBIOS)");
                        }
                    } else {
                        kv_header_2(ui, "Freq (MHz)", "Div", 62.0);
                        for (i, freq) in self.mem_dpm_freq.iter_mut().enumerate().take(4) {
                            let active = freq[0] > 0;
                            ui.add_enabled_ui(active, |ui| {
                                kv_row_2(ui, &format!("DPM {}", i), &format!("DPM{} · {}", i, uclk_lbl), freq, 62.0);
                            }).response.on_disabled_hover_text("Unused DPM state (0 MHz in VBIOS)");
                        }
                    }
                });
            }
            if show_pcieandlinkclocks {
                draw_card(ui, "PCIe & LCLK", |ui| {
                    let (gen_tag, lane_tag, lclk_tag) = arch.pcie_and_lclk_offset_labels();
                    kv_header_2(ui, "Min", "Max", 62.0);
                    kv_row_2(ui, "PCIe Gen", gen_tag, &mut self.pcie_gen_speed, 62.0);
                    kv_row_2(ui, "PCIe Lanes", lane_tag, &mut self.pcie_lane_count, 62.0);
                    kv_row_2(ui, "LCLK (MHz)", lclk_tag, &mut self.lclk_mhz, 62.0);

                    let (min_gen, min_lanes) = arch.decode_pcie_link(self.pcie_gen_speed[0], self.pcie_lane_count[0]);
                    let (max_gen, max_lanes) = arch.decode_pcie_link(self.pcie_gen_speed[1], self.pcie_lane_count[1]);
                    let raw_lane_invalid = !(1..=6).contains(&self.pcie_lane_count[0])
                        || !(1..=6).contains(&self.pcie_lane_count[1]);
                    ui.add_space(4.0);
                    if raw_lane_invalid {
                        ui.colored_label(
                            egui::Color32::from_rgb(245, 75, 95),
                            format!(
                                "Invalid PCIe Lane enum ({} / {}): use 1..=6 (1=x1, 2=x2, 3=x4, 4=x8, 5=x12, 6=x16)",
                                self.pcie_lane_count[0], self.pcie_lane_count[1]
                            ),
                        );
                    } else {
                        ui.colored_label(
                            egui::Color32::from_rgb(130, 195, 255),
                            format!(
                                "Decoded Link: Gen {} -> Gen {}  |  x{} -> x{} lanes",
                                min_gen, max_gen, min_lanes, max_lanes
                            ),
                        );
                    }
                    ui.small("Enum codes — Gen: 0=Gen1, 1=Gen2, 2=Gen3, 3=Gen4 | Lanes: 1=x1, 2=x2, 3=x4, 4=x8, 5=x12, 6=x16");
                });
            }
        });

    }
}

