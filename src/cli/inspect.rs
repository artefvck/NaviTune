#![allow(unused_imports)]
use super::*;
use crate::ppt_arch::PptArch;
use crate::vbios;

pub(super) fn print_help() {
    println!("NaviTune (navitune) - AMD Radeon PowerPlayTable & VBIOS CLI / GUI\n  navitune --inspect <file.rom|file.bin>\n  navitune --dump-all <file.rom|file.bin>\n  navitune --export-oc <file> [out.plist]\n  navitune --export-reg <file> [out.reg]\n  navitune --preset <quiet-undervolt|balanced-oc|auto-fix> <file> [--export-rom out.rom] [--export-bin out.bin] [--export-mpt out.mpt] [--export-oc out.plist] [--export-kext out.kext] [--export-reg out.reg]
  navitune --diff <file_a> <file_b> [--json]
  navitune --export-bin <file.rom> <out.bin>
  navitune --audit <file.rom|file.bin> [--json]");
}

pub(super) fn cmd_inspect(path: &str) -> Result<(), String> {
    let (mut app, _) = load_app_from_path(path)?;
    app.sync_fields_to_buffer();
    print!("{}", app.format_inspect_report(path));
    Ok(())
}

pub(super) fn cmd_dump_all(path: &str) -> Result<(), String> {
    let (mut app, _) = load_app_from_path(path)?;
    app.sync_fields_to_buffer();
    print!("{}", app.format_inspect_report(path));
    Ok(())
}

pub(super) fn json_esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub(super) fn cmd_dump_all_json(path: &str) -> Result<(), String> {
    let (mut app, vbios_off) = load_app_from_path(path)?;
    app.sync_fields_to_buffer();
    let arch = PptArch::detect(&app.raw_buffer);
    let (frev, crev, trev) = (
        app.raw_buffer.get(2).copied().unwrap_or(0),
        app.raw_buffer.get(3).copied().unwrap_or(0),
        app.raw_buffer.get(4).copied().unwrap_or(0),
    );
    let (smu_mask, bits) = if arch.is_gcn_subtable() && app.raw_buffer.len() >= 0x17 {
        let caps = u32::from_le_bytes([
            app.raw_buffer[0x13],
            app.raw_buffer[0x14],
            app.raw_buffer[0x15],
            app.raw_buffer[0x16],
        ]) as u64;
        let b: Vec<String> = (0..32usize)
            .filter(|&bit| (caps & (1u64 << bit)) != 0)
            .map(|bit| bit.to_string())
            .collect();
        (caps, b)
    } else {
        let mut m = 0u64;
        let mut b = Vec::new();
        for (bit, &en) in app.smu_features.iter().enumerate() {
            if en {
                m |= 1u64 << bit;
                b.push(bit.to_string());
            }
        }
        (m, b)
    };
    let mut cards_json = Vec::new();
    for card in PptArch::ALL_CARDS {
        if app.is_card_usable(card) {
            cards_json.push(format!(
                r#"{{"card":"{}","fields":"{}"}}"#,
                json_esc(arch.card_title(card)),
                json_esc(arch.card_inspect_fields(card, &app.raw_buffer))
            ));
        }
    }
    let vb = vbios_off
        .map(|off| off.to_string())
        .unwrap_or_else(|| "null".to_string());
    println!(
        r#"{{
  "file": "{}",
  "vbios_offset": {},
  "architecture": "{:?}",
  "revision": "{:02X}.{:02X}.{:02X}",
  "size_bytes": {},
  "smu_mask_hex": "0x{:016X}",
  "smu_enabled_bits": [{}],
  "gfx_mhz": [{}, {}],
  "soc_mhz": [{}, {}],
  "fclk_mhz": [{}, {}],
  "uclk_dpm_mhz": [{}, {}, {}, {}],
  "volt_gfx_mv": [{}, {}],
  "volt_soc_mv": [{}, {}],
  "power_limit_w": {},
  "tdc_a": [{}, {}],
  "throttler_policy_hex": "0x{:08X}",
  "debug_overrides_hex": "0x{:08X}",
  "temp_limits_c": {:?},
  "fan": {{ "pwm_min": {}, "max_rpm": {}, "target_temp_c": {}, "zero_rpm": {} }},
  "supported_cards": [{}]
}}"#,
        json_esc(path),
        vb,
        arch,
        frev,
        crev,
        trev,
        app.raw_buffer.len(),
        smu_mask,
        bits.join(", "),
        app.freq_gfx[0],
        app.freq_gfx[1],
        app.freq_soc[0],
        app.freq_soc[1],
        app.freq_fclk[0],
        app.freq_fclk[1],
        app.mem_dpm_freq[0][0],
        app.mem_dpm_freq[1][0],
        app.mem_dpm_freq[2][0],
        app.mem_dpm_freq[3][0],
        app.volt_gfx[0],
        app.volt_gfx[1],
        app.volt_soc[0],
        app.volt_soc[1],
        app.power_limit_w,
        app.tdc_gfx,
        app.tdc_soc,
        if arch == PptArch::Rdna2 && app.raw_buffer.len() >= 0x392 { u32::from_le_bytes([app.raw_buffer[0x38E], app.raw_buffer[0x38F], app.raw_buffer[0x390], app.raw_buffer[0x391]]) } else { 0 },
        if arch == PptArch::Rdna2 && app.raw_buffer.len() >= 0x82A { u32::from_le_bytes([app.raw_buffer[0x826], app.raw_buffer[0x827], app.raw_buffer[0x828], app.raw_buffer[0x829]]) } else { 0 },
        app.temp_limits,
        app.fan_pwm_min,
        app.fan_max_rpm,
        app.fan_target_temp,
        app.fan_zero_rpm_enable,
        cards_json.join(", ")
    );
    Ok(())
}
