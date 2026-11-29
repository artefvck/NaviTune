use crate::card_layout::draw_card;
use crate::PowerPlayApp;
use eframe::egui;

#[derive(Clone, Debug)]
struct ClassicWattmanState {
    initialized: bool,
    f_pts: [i32; 3],
    stock_v_pts: [i32; 3],
    v_pts: [i32; 3],
    write_to_offset_table: bool,
    apply_smu11_correction: bool,
    couple_fan_to_vf: bool,
}

impl Default for ClassicWattmanState {
    fn default() -> Self {
        Self {
            initialized: false,
            f_pts: [500, 1400, 2400],
            stock_v_pts: [775, 950, 1150],
            v_pts: [775, 920, 1050],
            write_to_offset_table: true,
            apply_smu11_correction: true,
            couple_fan_to_vf: true,
        }
    }
}

fn navitune_config_dir() -> Option<std::path::PathBuf> {
    if let Some(d) = std::env::var_os("APPDATA").or_else(|| std::env::var_os("LOCALAPPDATA")) {
        return Some(std::path::PathBuf::from(d).join("navitune"));
    }
    std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config").join("navitune"))
}

fn load_saved_classic_mid(tag: &str) -> Option<(i32, i32)> {
    let txt = std::fs::read_to_string(navitune_config_dir()?.join("classic_mid.cfg")).ok()?;
    for line in txt.lines() {
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == tag {
                if let Some((m_s, sv_s)) = v.split_once(',') {
                    if let (Ok(mhz), Ok(sv)) = (m_s.trim().parse::<i32>(), sv_s.trim().parse::<i32>()) {
                        return Some((mhz, sv));
                    }
                } else if let Ok(mhz) = v.trim().parse::<i32>() {
                    return Some((mhz, 0));
                }
            }
        }
    }
    None
}

fn save_classic_mid(tag: &str, mid_mhz: i32, stock_mid_mv: i32) {
    let Some(dir) = navitune_config_dir() else { return; };
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("classic_mid.cfg");
    let mut lines: Vec<String> = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains('=') && !l.starts_with(&format!("{}=", tag)))
        .map(String::from)
        .collect();
    lines.push(format!("{}={},{}", tag, mid_mhz, stock_mid_mv));
    let _ = std::fs::write(path, lines.join("\n") + "\n");
}

fn fit_quadratic_3pts(f_mhz: [i32; 3], v_volts: [f64; 3]) -> (f64, f64, f64) {
    let (x0, x1, x2) = ((f_mhz[0] as f64) / 1000.0, (f_mhz[1] as f64) / 1000.0, (f_mhz[2] as f64) / 1000.0);
    let (y0, y1, y2) = (v_volts[0], v_volts[1], v_volts[2]);
    let (d0, d1, d2) = ((x0 - x1) * (x0 - x2), (x1 - x0) * (x1 - x2), (x2 - x0) * (x2 - x1));
    if d0.abs() < 1e-9 || d1.abs() < 1e-9 || d2.abs() < 1e-9 {
        return (0.0, 0.0, y2);
    }
    let (l0, l1, l2) = (y0 / d0, y1 / d1, y2 / d2);
    (l0 + l1 + l2, -(l0 * (x1 + x2) + l1 * (x0 + x2) + l2 * (x0 + x1)), l0 * x1 * x2 + l1 * x0 * x2 + l2 * x0 * x1)
}

fn solve_igors_lab_offset(f_mhz: [i32; 3], stock_v_mv: [i32; 3], mod_v_mv: [i32; 3], stock_abc: (f64, f64, f64), smu11_corr: bool) -> (f64, f64, f64) {
    let (sa, sb, sc) = stock_abc;
    let mut res_stock = [0.0f64; 3];
    for i in 0..3 {
        let x = (f_mhz[i] as f64) / 1000.0;
        res_stock[i] = (stock_v_mv[i] as f64) / 1000.0 - (sa * x * x + sb * x + sc);
    }
    let (d, e, f) = fit_quadratic_3pts(f_mhz, res_stock);
    let mut yn = [(mod_v_mv[0] as f64) / 1000.0, (mod_v_mv[1] as f64) / 1000.0, (mod_v_mv[2] as f64) / 1000.0];
    if smu11_corr { yn[0] -= 0.009; yn[2] += 0.013; }
    let mut res_mod = [0.0f64; 3];
    for i in 0..3 {
        let x = (f_mhz[i] as f64) / 1000.0;
        res_mod[i] = yn[i] - (d * x * x + e * x + f);
    }
    fit_quadratic_3pts(f_mhz, res_mod)
}

fn invert_igors_lab_mod_v(f_mhz: [i32; 3], stock_v_mv: [i32; 3], stock_abc: (f64, f64, f64), off_abc: (f64, f64, f64), smu11_corr: bool) -> [i32; 3] {
    let ((sa, sb, sc), (oa, ob, oc)) = (stock_abc, off_abc);
    let mut res_stock = [0.0f64; 3];
    for i in 0..3 {
        let x = (f_mhz[i] as f64) / 1000.0;
        res_stock[i] = (stock_v_mv[i] as f64) / 1000.0 - (sa * x * x + sb * x + sc);
    }
    let (d, e, f) = fit_quadratic_3pts(f_mhz, res_stock);
    let mut out = [0i32; 3];
    for i in 0..3 {
        let x = (f_mhz[i] as f64) / 1000.0;
        let mut y = (d * x * x + e * x + f) + (oa * x * x + ob * x + oc);
        if smu11_corr { if i == 0 { y += 0.009; } else if i == 2 { y -= 0.013; } }
        out[i] = (y * 1000.0).round().clamp(650.0, 1350.0) as i32;
    }
    out
}

impl PowerPlayApp {
    pub fn draw_classic_tab(&mut self, ui: &mut egui::Ui) {
        if self.raw_buffer.is_empty() {
            draw_card(ui, "Classic Adrenalin WattMan — 3-Point V/F & Fan Curve", |ui| {
                ui.label("No table loaded. Click Load or Select GPU Path... first to tune Min / Mid / Max V/F and Fan curves.");
            });
            return;
        }
        let arch = crate::ppt_arch::PptArch::detect(&self.raw_buffer);
        let (_, _, safe_v_cap, _, _) = arch.safe_tune_bounds();
        let state_id = egui::Id::new("classic_wattman_state");
        let gen_id = egui::Id::new("classic_wattman_gen");
        let force_id = egui::Id::new("classic_force_sync");
        let last_gen = ui.ctx().data(|d| d.get_temp::<u64>(gen_id).unwrap_or(u64::MAX));
        let force_sync = ui.ctx().data_mut(|d| {
            let f = d.get_temp::<bool>(force_id).unwrap_or(false);
            if f { d.insert_temp(force_id, false); }
            f
        });
        let mut st = ui.ctx().data(|d| d.get_temp::<ClassicWattmanState>(state_id).unwrap_or_default());

        let table_sig = format!("{}_{}_{}_{}", arch.label(), self.raw_buffer.len(), self.freq_gfx[0], self.freq_gfx[1]);
        if !st.initialized || last_gen != self.baseline_gen || force_sync {
            let mut base_app = PowerPlayApp::default();
            if !self.baseline_buffer.is_empty() { base_app.apply_ppt_bytes(self.baseline_buffer.clone(), "baseline"); }
            let f0 = self.freq_gfx[0].max(300);
            let f2 = self.freq_gfx[1].max(f0 + 200);
            let f1 = (f0 + f2) / 2;
            let bv0 = if base_app.volt_gfx[0] > 0 { base_app.volt_gfx[0] } else if self.volt_gfx[0] > 0 { self.volt_gfx[0] } else { 750 };
            let bv2 = if base_app.volt_gfx[1] > 0 { base_app.volt_gfx[1] } else if self.volt_gfx[1] > 0 { self.volt_gfx[1] } else { safe_v_cap };
            let has_off = self.static_off_a[0].abs() > 1e-7 || self.static_off_b[0].abs() > 1e-7 || self.static_off_c[0].abs() > 1e-7;
            let saved_pair = if has_off { load_saved_classic_mid(&table_sig) } else { None };
            let f_mid = saved_pair.map(|(m, _)| m).unwrap_or(f1).clamp(f0 + 50, (f2 - 50).max(f0 + 50));

            let (fg0, fg1, fg2) = (f0 as f64 / 1000.0, f_mid as f64 / 1000.0, f2 as f64 / 1000.0);
            let (va, vb, vc) = (self.static_volt_a[0], self.static_volt_b[0], self.static_volt_c[0]);
            let has_vid = va.abs() > 1e-7 || vb.abs() > 1e-7;
            let default_s1 = if has_vid {
                let (q0, q1, q2) = (va * fg0 * fg0 + vb * fg0 + vc, va * fg1 * fg1 + vb * fg1 + vc, va * fg2 * fg2 + vb * fg2 + vc);
                let span = q2 - q0;
                if span.abs() > 1e-6 { ((bv0 as f64) + ((bv2 - bv0) as f64) * ((q1 - q0) / span).clamp(0.15, 0.85)).round() as i32 } else { (bv0 + bv2) / 2 }
            } else { (bv0 + bv2) / 2 };
            let s1 = saved_pair.and_then(|(_, sv)| (sv > 0).then_some(sv)).unwrap_or(default_s1);
            st.f_pts = [f0, f_mid, f2];
            st.stock_v_pts = [bv0, s1, bv2];

            if has_off && arch.has_static_vid_coeffs() {
                let mut rec = invert_igors_lab_mod_v(st.f_pts, st.stock_v_pts, (va, vb, vc), (self.static_off_a[0], self.static_off_b[0], self.static_off_c[0]), st.apply_smu11_correction);
                if self.volt_gfx[1] > 0 && self.volt_gfx[1] != bv2 { rec[2] = self.volt_gfx[1]; }
                st.v_pts = rec;
            } else {
                let v0 = if self.volt_gfx[0] > 0 { self.volt_gfx[0] } else { bv0 };
                let v2 = if self.volt_gfx[1] > 0 { self.volt_gfx[1].max(v0) } else { bv2 };
                let t_mid = if f2 > f0 { ((f_mid - f0) as f64 / (f2 - f0) as f64).clamp(0.05, 0.95) } else { 0.5 };
                let v1 = ((v0 as f64 + (v2 - v0) as f64 * t_mid).round() as i32).clamp(v0, v2);
                st.v_pts = [v0, v1, v2];
            }
            st.initialized = true;
            ui.ctx().data_mut(|d| d.insert_temp(gen_id, self.baseline_gen));
        }

        let (sol_a, sol_b, sol_c) = if st.write_to_offset_table {
            solve_igors_lab_offset(st.f_pts, st.stock_v_pts, st.v_pts, (self.static_volt_a[0], self.static_volt_b[0], self.static_volt_c[0]), st.apply_smu11_correction)
        } else {
            fit_quadratic_3pts(st.f_pts, [(st.v_pts[0] as f64) / 1000.0, (st.v_pts[1] as f64) / 1000.0, (st.v_pts[2] as f64) / 1000.0])
        };

        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("Classic Adrenalin WattMan — 3-Point V/F & Fan Curve ({})", arch.label()));
            ui.separator();
            if ui.button("Sync From Table").clicked() { st.initialized = false; }
            if ui.button("Apply Classic Curve (a, b, c + Fan)").clicked() {
                self.freq_gfx = [st.f_pts[0], st.f_pts[2]];
                if self.volt_gfx[1] > 0 {
                    if st.write_to_offset_table && arch.has_static_vid_coeffs() { self.volt_gfx[1] = st.v_pts[2]; }
                    else { self.volt_gfx = [st.v_pts[0], st.v_pts[2]]; }
                }
                save_classic_mid(&table_sig, st.f_pts[1], st.stock_v_pts[1]);
                self.gpu_clock_curve = true;
                if arch.has_static_vid_coeffs() {
                    if st.write_to_offset_table { self.static_off_a[0] = sol_a; self.static_off_b[0] = sol_b; self.static_off_c[0] = sol_c; }
                    else { self.static_volt_a[0] = sol_a; self.static_volt_b[0] = sol_b; self.static_volt_c[0] = sol_c; }
                }
                if st.couple_fan_to_vf && self.fan_target_gfx_clock > 0 { self.fan_target_gfx_clock = st.f_pts[2]; }
                self.sync_fields_to_buffer();
                ui.ctx().data_mut(|d| {
                    d.insert_temp(egui::Id::new("ppt_dirty"), true);
                    d.insert_temp(egui::Id::new("smu_calc_force_sync"), true);
                });
                self.status_msg = format!("Applied Igor's LAB 3-Point V/F ({}..{}..{} MHz @ {}..{}..{} mV) | a={:.6}, b={:.6}, c={:.6}", st.f_pts[0], st.f_pts[1], st.f_pts[2], st.v_pts[0], st.v_pts[1], st.v_pts[2], sol_a, sol_b, sol_c);
            }
        });
        ui.add_space(6.0);

        let vmax_snapshot = st.v_pts[2];
        crate::card_layout::two_col_cards_adaptive(ui, "classic_wattman_cols", true, true, |ui| {
            draw_card(ui, "1. Adrenalin 3-Point V/F Curve (Igor's LAB Solver)", |ui| {
                egui::Grid::new("classic_vf_3pt_grid").num_columns(4).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
                    ui.strong("DPM State Point"); ui.strong("Freq (MHz)"); ui.strong("Stock (mV)"); ui.strong("Modded (mV)"); ui.end_row();
                    for (idx, lbl) in [(0usize, "Point 1 (Bottom)"), (1, "Point 2 (Mid)"), (2, "Point 3 (Top)")] {
                        ui.label(lbl);
                        ui.add(egui::DragValue::new(&mut st.f_pts[idx]).range(300..=3500).speed(5).suffix(" MHz"));
                        ui.add(egui::DragValue::new(&mut st.stock_v_pts[idx]).range(650..=1350).speed(5).suffix(" mV"));
                        ui.add(egui::DragValue::new(&mut st.v_pts[idx]).range(650..=1350).speed(5).suffix(" mV"));
                        ui.end_row();
                    }
                });
                st.f_pts[1] = st.f_pts[1].clamp(st.f_pts[0] + 50, (st.f_pts[2] - 50).max(st.f_pts[0] + 50));
                st.v_pts[1] = st.v_pts[1].clamp(st.v_pts[0], st.v_pts[2].max(st.v_pts[0]));
                ui.add_space(6.0);
                if arch.has_static_vid_coeffs() {
                    ui.horizontal_wrapped(|ui| {
                        ui.radio_value(&mut st.write_to_offset_table, true, "Write to Voltage Offset (0x7AA — Safe AVFS)");
                        ui.radio_value(&mut st.write_to_offset_table, false, "Write to Base VID Curve (0x74E)");
                    });
                    if st.write_to_offset_table {
                        crate::ui_theme::green_checkbox(ui, &mut st.apply_smu11_correction, "SMU11 Endpoint Correction (+13 mV Top / -9 mV Bottom — Igor's LAB)");
                    }
                    ui.add_space(4.0);
                    ui.monospace(format!("Modded Params (0x7AA): a = {:.6} | b = {:.6} | c = {:.6}", sol_a, sol_b, sol_c));
                } else {
                    ui.colored_label(egui::Color32::from_rgb(160, 175, 195), "This architecture uses hardware AVFS/DPM tables; Apply updates Min/Max clock & voltage envelope.");
                }
            });
        }, |ui| {
            draw_card(ui, "2. Coupled 5-Point Fan Speed Curve (WattMan Style)", |ui| {
                ui.horizontal_wrapped(|ui| {
                    crate::ui_theme::green_checkbox(ui, &mut st.couple_fan_to_vf, "Link Fan Target to V/F Max");
                    crate::ui_theme::green_checkbox(ui, &mut self.fan_zero_rpm_enable, "Zero RPM");
                    if ui.button("Auto-Scale Fan to V/F Load").clicked() {
                        let v_ratio = ((vmax_snapshot as f32 - 900.0) / 250.0).clamp(0.0, 1.2);
                        let has_slots = self.fan_curve_temp.iter().any(|&t| t > 0) || self.fan_curve_pwm.iter().any(|&p| p > 0);
                        if has_slots {
                            let peak_pwm = (52.0 + v_ratio * 28.0).round() as i32;
                            let base_t = if self.fan_start_temp > 0 { self.fan_start_temp } else { 50 };
                            let span_t = (self.fan_target_temp.max(base_t + 20) - base_t).max(20);
                            for p_i in 0..5 {
                                self.fan_curve_temp[p_i] = base_t + (span_t * (p_i as i32)) / 4;
                                self.fan_curve_pwm[p_i] = (self.fan_pwm_min.max(20) + ((peak_pwm - self.fan_pwm_min.max(20)) * (p_i as i32)) / 4).clamp(0, 100);
                            }
                        } else { self.fan_target_temp = (72.0 + v_ratio * 6.0).round() as i32; }
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ppt_dirty"), true));
                    }
                });
                ui.add_space(4.0);
                if arch.has_5point_fan_curve_slots() {
                    egui::Grid::new("classic_fan_5pt_grid").num_columns(3).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
                        ui.strong("Fan Point"); ui.strong("Temp (°C)"); ui.strong("PWM (%)"); ui.end_row();
                        for i in 0..5 {
                            ui.label(format!("P{}", i + 1));
                            if ui.add(egui::DragValue::new(&mut self.fan_curve_temp[i]).range(25..=110).suffix(" °C")).changed() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ppt_dirty"), true)); }
                            if ui.add(egui::DragValue::new(&mut self.fan_curve_pwm[i]).range(0..=100).suffix(" %")).changed() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ppt_dirty"), true)); }
                            ui.end_row();
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label("Min PWM:"); ui.add(egui::DragValue::new(&mut self.fan_pwm_min).range(0..=100).suffix(" %"));
                        ui.label("Target Temp:"); ui.add(egui::DragValue::new(&mut self.fan_target_temp).range(40..=105).suffix(" °C"));
                    });
                }
            });
        });

        draw_card(ui, "3. Classic 3-Point Quadratic V/F Curve (Drag Bottom / Mid / Top Points)", |ui| {
            let desired = egui::vec2(ui.available_width().max(260.0), 185.0);
            let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click_and_drag());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(18, 23, 33));
            painter.rect_stroke(rect, 6.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(52, 66, 92)));
            let plot = egui::Rect::from_min_max(egui::pos2(rect.left() + 44.0, rect.top() + 14.0), egui::pos2(rect.right() - 18.0, rect.bottom() - 22.0));
            if plot.width() > 20.0 && plot.height() > 20.0 {
                let f_axis_min = 300.0_f32;
                let f_axis_max = (self.oc_gfx_clock[1].max(st.f_pts[2]).max(2400) as f32 + 100.0).min(3500.0);
                let (v_lo, v_hi) = (650.0_f32, (st.stock_v_pts[2].max(st.v_pts[2]) as f32 + 60.0).max(1200.0));
                let to_scr = |f: f32, v: f32| -> egui::Pos2 {
                    let nx = ((f - f_axis_min) / (f_axis_max - f_axis_min)).clamp(0.0, 1.0);
                    let ny = ((v - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);
                    egui::pos2(plot.left() + nx * plot.width(), plot.bottom() - ny * plot.height())
                };
                let from_scr = |pos: egui::Pos2| -> (i32, i32) {
                    let nx = ((pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0);
                    let ny = ((plot.bottom() - pos.y) / plot.height()).clamp(0.0, 1.0);
                    ((f_axis_min + nx * (f_axis_max - f_axis_min)).round() as i32, (v_lo + ny * (v_hi - v_lo)).round() as i32)
                };
                for mv in [700, 850, 1000, 1150, 1300] {
                    if (mv as f32) > v_hi { continue; }
                    let y = to_scr(f_axis_min, mv as f32).y;
                    painter.line_segment([egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)], egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(120, 145, 185, 28)));
                    painter.text(egui::pos2(rect.left() + 4.0, y), egui::Align2::LEFT_CENTER, format!("{}mV", mv), egui::FontId::proportional(10.0), egui::Color32::from_rgb(145, 165, 195));
                }
                for mhz in [500, 1000, 1500, 2000, 2500, 3000] {
                    if (mhz as f32) >= f_axis_max { continue; }
                    let x = to_scr(mhz as f32, v_lo).x;
                    painter.line_segment([egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())], egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(120, 145, 185, 28)));
                    painter.text(egui::pos2(x, rect.bottom() - 4.0), egui::Align2::CENTER_BOTTOM, format!("{}MHz", mhz), egui::FontId::proportional(10.0), egui::Color32::from_rgb(145, 165, 195));
                }
                let drag_id = egui::Id::new("classic_vf_drag_pt");
                if response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let nearest = (0..3usize).map(|i| (i, to_scr(st.f_pts[i] as f32, st.v_pts[i] as f32))).filter(|(_, hp)| hp.distance(pos) <= 18.0).min_by(|a, b| a.1.distance(pos).partial_cmp(&b.1.distance(pos)).unwrap_or(std::cmp::Ordering::Equal)).map(|(i, _)| i);
                        ui.ctx().data_mut(|d| d.insert_temp(drag_id, nearest));
                    }
                }
                if response.dragged() {
                    let active: Option<usize> = ui.ctx().data(|d| d.get_temp(drag_id)).flatten();
                    if let (Some(pid), Some(pos)) = (active, response.interact_pointer_pos()) {
                        let (nf, nv) = from_scr(pos);
                        let ceil_f = f_axis_max as i32;
                        match pid {
                            0 => { st.f_pts[0] = nf.clamp(300, (st.f_pts[1] - 50).max(300)); st.v_pts[0] = nv.clamp(650, st.v_pts[1].max(650)); }
                            1 => { st.f_pts[1] = nf.clamp(st.f_pts[0] + 50, (st.f_pts[2] - 50).max(st.f_pts[0] + 50)); st.v_pts[1] = nv.clamp(st.v_pts[0], st.v_pts[2].max(st.v_pts[0])); }
                            _ => { st.f_pts[2] = nf.clamp(st.f_pts[1] + 50, ceil_f); st.v_pts[2] = nv.clamp(st.v_pts[1].max(650), 1350); }
                        }
                    }
                }
                if response.drag_stopped() { ui.ctx().data_mut(|d| d.insert_temp(drag_id, None::<usize>)); }

                let (sqa, sqb, sqc) = fit_quadratic_3pts(st.f_pts, [(st.stock_v_pts[0] as f64) / 1000.0, (st.stock_v_pts[1] as f64) / 1000.0, (st.stock_v_pts[2] as f64) / 1000.0]);
                let (f0, f2) = (st.f_pts[0] as f32, (st.f_pts[2] as f32).max(st.f_pts[0] as f32 + 100.0));
                let mut stock_pts = Vec::with_capacity(29);
                for s in 0..=28 { let f = f0 + (s as f32 / 28.0) * (f2 - f0); let fg = (f as f64) / 1000.0; stock_pts.push(to_scr(f, ((sqa * fg * fg + sqb * fg + sqc) * 1000.0) as f32)); }
                for w in stock_pts.windows(2) { painter.line_segment([w[0], w[1]], egui::Stroke::new(1.2_f32, egui::Color32::from_rgba_unmultiplied(150, 175, 215, 95))); }

                let (qa, qb, qc) = fit_quadratic_3pts(st.f_pts, [(st.v_pts[0] as f64) / 1000.0, (st.v_pts[1] as f64) / 1000.0, (st.v_pts[2] as f64) / 1000.0]);
                let mut pts = Vec::with_capacity(29);
                for s in 0..=28 { let f = f0 + (s as f32 / 28.0) * (f2 - f0); let fg = (f as f64) / 1000.0; pts.push(to_scr(f, ((qa * fg * fg + qb * fg + qc) * 1000.0) as f32)); }
                for w in pts.windows(2) { painter.line_segment([w[0], w[1]], egui::Stroke::new(2.2_f32, egui::Color32::from_rgb(240, 88, 108))); }
                let active_pt: Option<usize> = ui.ctx().data(|d| d.get_temp(drag_id)).flatten();
                let hover_pos = response.hover_pos();
                for (idx, tag) in [(0usize, "Bottom"), (1, "Mid"), (2, "Top")] {
                    let p = to_scr(st.f_pts[idx] as f32, st.v_pts[idx] as f32);
                    let is_hot = active_pt == Some(idx) || hover_pos.is_some_and(|hp| p.distance(hp) <= 14.0);
                    if is_hot {
                        ui.ctx().set_cursor_icon(if active_pt.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                        painter.text(egui::pos2(plot.left() + 6.0, plot.top() + 4.0), egui::Align2::LEFT_TOP, format!("{} Point: {} MHz · {} mV (Stock {} mV)", tag, st.f_pts[idx], st.v_pts[idx], st.stock_v_pts[idx]), egui::FontId::proportional(10.5), egui::Color32::from_rgb(255, 215, 110));
                    }
                    painter.circle_filled(p, if is_hot { 7.0 } else { 5.5 }, egui::Color32::from_rgb(255, 200, 75));
                    painter.circle_stroke(p, if is_hot { 7.0 } else { 5.5 }, egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(18, 23, 33)));
                    painter.text(egui::pos2(p.x, p.y - 9.0), egui::Align2::CENTER_BOTTOM, format!("{} ({}MHz/{}mV)", tag, st.f_pts[idx], st.v_pts[idx]), egui::FontId::proportional(10.0), egui::Color32::from_rgb(230, 238, 250));
                }
            }
        });

        ui.ctx().data_mut(|d| d.insert_temp(state_id, st));
    }
}
