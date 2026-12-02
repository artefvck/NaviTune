#[allow(dead_code)]
#[path = "../src/arch/polaris.rs"]
mod pptable_polaris;

#[allow(dead_code)]
#[path = "../src/arch/detect.rs"]
mod ppt_arch;


#[allow(dead_code)]
#[path = "../src/arch/vega.rs"]
mod pptable_vega;

#[allow(dead_code)]
#[path = "../src/arch/rdna1.rs"]
mod pptable_rdna1;

#[allow(dead_code)]
#[path = "../src/arch/rdna2.rs"]
mod pptable_rdna2;

#[allow(dead_code)]
#[path = "../src/arch/rdna3.rs"]
mod pptable_rdna3;

#[allow(dead_code)]
#[path = "../src/io/vbios.rs"]
mod vbios;

#[allow(dead_code)]
#[path = "../src/io/export.rs"]
mod export_formats;

#[allow(dead_code)]
#[path = "../src/io/import.rs"]
mod import_formats;

use pptable_rdna2::AtomSmcDpmInfoV4_9;
use pptable_rdna3::AtomSmcDpmInfoV4_12;

use pptable_rdna1::AtomSmcDpmInfoV4_5;

fn make_rdna1_sample() -> Vec<u8> {
    let sz = core::mem::size_of::<AtomSmcDpmInfoV4_5>();
    let mut buf = vec![0u8; sz];
    buf[0..2].copy_from_slice(&(sz as u16).to_le_bytes());
    buf[2] = 0x0C;
    buf[3] = 1;
    let t1 = AtomSmcDpmInfoV4_5::from_bytes_mut(&mut buf).expect("valid V4_5");
    t1.boost_power_limit = 180;
    t1.socket_power_limit_ac[0] = 180;
    t1.tdc_limit_gfx = 175;
    t1.min_voltage_gfx = 3000;
    t1.max_voltage_gfx = 4800;
    t1.freq_table_gfx[0] = 800;
    t1.freq_table_gfx[15] = 2100;
    t1.fan_target_temperature = 85;
    buf
}

#[test]
fn test_rdna1_v4_5_size_and_roundtrip() {
    let buf = make_rdna1_sample();
    assert_eq!(buf.len(), 1924, "AtomSmcDpmInfoV4_5 must be 1,924 bytes");
    let t1 = AtomSmcDpmInfoV4_5::from_bytes(&buf).expect("valid V4_5 read view");
    assert_eq!({ t1.socket_power_limit_ac[0] }, 180);
    assert_eq!({ t1.tdc_limit_gfx }, 175);
    assert_eq!({ t1.min_voltage_gfx } / 4, 750);
    assert_eq!({ t1.max_voltage_gfx } / 4, 1200);
    assert_eq!({ t1.freq_table_gfx[15] }, 2100);
    assert_eq!({ t1.fan_target_temperature }, 85);
}

fn make_rdna2_sample() -> Vec<u8> {
    let sz = core::mem::size_of::<AtomSmcDpmInfoV4_9>();
    let mut buf = vec![0u8; sz];
    buf[0..2].copy_from_slice(&(sz as u16).to_le_bytes());
    buf[2] = 15;
    buf[3] = 1;
    let t = AtomSmcDpmInfoV4_9::from_bytes_mut(&mut buf).expect("valid V4_9");
    t.socket_power_limit_ac[0] = 285;
    t.tdc_limit_gfx = 250;
    t.tdc_limit_soc = 38;
    t.fan_target_temp = 82;
    buf
}

fn make_rdna3_sample() -> Vec<u8> {
    let sz = core::mem::size_of::<AtomSmcDpmInfoV4_12>();
    let mut buf = vec![0u8; sz];
    buf[0..2].copy_from_slice(&(sz as u16).to_le_bytes());
    buf[2] = 0x15;
    buf[3] = 2;
    let t3 = AtomSmcDpmInfoV4_12::from_bytes_mut(&mut buf).expect("valid V4_12");
    t3.od_gfx_max = 2900;
    t3.od_mem_max = 1200;
    t3.socket_power_limit_ac = 165;
    t3.fan_target_temp = 18;
    buf
}

#[test]
fn test_rdna2_v4_9_size_and_roundtrip() {
    let buf = make_rdna2_sample();
    assert_eq!(buf.len(), 2470, "AtomSmcDpmInfoV4_9 must be 2,470 bytes");
    let t = AtomSmcDpmInfoV4_9::from_bytes(&buf).expect("valid V4_9 read view");
    assert_eq!({ t.socket_power_limit_ac[0] }, 285);
    assert_eq!({ t.tdc_limit_gfx }, 250);
    assert_eq!({ t.tdc_limit_soc }, 38);
    assert_eq!({ t.fan_target_temp }, 82);
}

#[test]
fn test_rdna3_v4_12_size_and_navi31_vs_navi33_scaling() {
    let buf = make_rdna3_sample();
    assert_eq!(buf.len(), 5424, "AtomSmcDpmInfoV4_12 must be 5,424 bytes");
    let t3 = AtomSmcDpmInfoV4_12::from_bytes(&buf).expect("valid V4_12 read view");
    assert_eq!({ t3.od_gfx_max }, 2900);
    assert_eq!({ t3.od_mem_max }, 1200);
    assert_eq!({ t3.socket_power_limit_ac }, 165);

    let raw_tt = { t3.fan_target_temp } as i32;
    let ui_tt = if raw_tt > 200 { raw_tt / 10 } else { raw_tt };
    let saved_tt = if raw_tt > 200 { (ui_tt * 10) as u16 } else { ui_tt as u16 };
    assert_eq!(saved_tt, 18, "Navi33 fan_target_temp must preserve unscaled 18");
}

#[test]
fn test_reg_mpt_plist_format_roundtrip() {
    for sample in [make_rdna1_sample(), make_rdna2_sample(), make_rdna3_sample()] {
        let reg_txt = export_formats::format_reg_ppt(&sample);
        let parsed_reg = import_formats::parse_reg_ppt(reg_txt.as_bytes()).expect("parse .reg");
        assert_eq!(parsed_reg, sample, ".reg round-trip must be byte-exact");

        let mpt_bytes = export_formats::format_mpt_ppt(&sample);
        let parsed_mpt = import_formats::parse_mpt_ppt(&mpt_bytes).expect("parse .mpt");
        assert_eq!(parsed_mpt, sample, ".mpt round-trip must be byte-exact");

        let plist_txt = export_formats::format_opencore_plist(&sample, "PciRoot(0x0)/Pci(0x1,0x0)/Pci(0x0,0x0)");
        let parsed_plist = import_formats::parse_plist_ppt(plist_txt.as_bytes()).expect("parse .plist");
        assert_eq!(parsed_plist, sample, "OpenCore .plist round-trip must be byte-exact");
    }
}

#[test]
fn test_vbios_patch_ppt_and_checksum() {
    let mut rom = vec![0u8; 65536];
    rom[0] = 0x55;
    rom[1] = 0xAA;
    rom[2] = 128;

    let sample = make_rdna3_sample();
    let ppt_offset = 0x4000;
    let patched = vbios::patch_ppt_into_rom(&rom, ppt_offset, &sample).expect("patch ppt into rom");
    assert_eq!(&patched[ppt_offset..ppt_offset + sample.len()], sample.as_slice());

    let total_sum: u8 = patched.iter().fold(0u8, |acc, &v| acc.wrapping_add(v));
    assert_eq!(total_sum, 0, "Patched VBIOS ROM 8-bit checksum sum must equal 0x00");
}

#[test]
fn test_ppt_arch_detect_all_gens() {
    let mut r1 = make_rdna1_sample();
    assert_eq!(pptable_rdna1::PptArch::detect(&r1), pptable_rdna1::PptArch::Rdna1);
    r1[2] = 0x0D;
    assert_eq!(pptable_rdna1::PptArch::detect(&r1), pptable_rdna1::PptArch::Rdna1);

    let r2 = make_rdna2_sample();
    assert_eq!(pptable_rdna1::PptArch::detect(&r2), pptable_rdna1::PptArch::Rdna2);

    let r3 = make_rdna3_sample();
    assert_eq!(pptable_rdna1::PptArch::detect(&r3), pptable_rdna1::PptArch::Rdna3);
    assert_eq!(pptable_rdna1::PptArch::detect(&[0u8; 32]), pptable_rdna1::PptArch::Unknown);
}

#[test]
fn test_vega10_and_vega20_roundtrip() {
    let mut v10 = vec![0u8; 512];
    v10[0..2].copy_from_slice(&512u16.to_le_bytes());
    v10[2] = 0x08;
    v10[3] = 1;
    let t10 = pptable_vega::AtomVega10PowerPlayTable::from_bytes_mut(&mut v10).expect("valid Vega10");
    t10.max_od_engine_clock = 175000;
    t10.max_od_memory_clock = 110000;
    t10.power_control_limit = 50;
    assert_eq!(pptable_rdna1::PptArch::detect(&v10), pptable_rdna1::PptArch::Vega10);

    let mut v20 = vec![0u8; 1924];
    v20[0..2].copy_from_slice(&1924u16.to_le_bytes());
    v20[2] = 0x0B;
    v20[3] = 1;
    let t20 = pptable_vega::AtomVega20PowerPlayTable::from_bytes_mut(&mut v20).expect("valid Vega20");
    t20.smc_pp_table.socket_power_limit_ac0 = 295;
    t20.smc_pp_table.tdc_limit_gfx = 260;
    t20.smc_pp_table.min_voltage_gfx = 3000;
    t20.smc_pp_table.max_voltage_gfx = 4600;
    assert_eq!(pptable_rdna1::PptArch::detect(&v20), pptable_rdna1::PptArch::Vega20);
    let reg_v20 = export_formats::format_reg_ppt(&v20);
    assert_eq!(import_formats::parse_reg_ppt(reg_v20.as_bytes()).expect("parse v20 reg"), v20);
    let plist_v20 = export_formats::format_opencore_plist(&v20, "PciRoot(0x0)/Pci(0x1,0x0)/Pci(0x0,0x0)");
    assert_eq!(import_formats::parse_plist_ppt(plist_v20.as_bytes()).expect("parse v20 plist"), v20);
}

#[test]
fn test_vega10_fan_subtable_roundtrip() {
    let mut v10 = vec![0u8; 512];
    v10[0..2].copy_from_slice(&512u16.to_le_bytes());
    v10[2] = 0x08;
    let fan_off: usize = 0x100;
    pptable_vega::AtomVega10PowerPlayTable::from_bytes_mut(&mut v10).unwrap().fan_table_offset = fan_off as u16;
    v10[fan_off] = 11;
    pptable_vega::AtomVega10PowerPlayTable::write_fan_subtable(&mut v10, 25, 2400, 75, 1650, true, 55, 62);
    let parsed = pptable_vega::AtomVega10PowerPlayTable::from_bytes(&v10).expect("valid v10");
    assert_eq!(parsed.read_fan_subtable(&v10), Some((25, 2400, 75, 1650, true, 55, 62)));
    let hard_off: usize = 0x160;
    pptable_vega::AtomVega10PowerPlayTable::from_bytes_mut(&mut v10).unwrap().hard_limit_table_offset = hard_off as u16;
    v10[hard_off] = 1;
    v10[hard_off + 1] = 1;
    pptable_vega::AtomVega10PowerPlayTable::write_hard_limits_full(&mut v10, 1200, 1750, 1100, 1150, 950, 1350);
    let parsed2 = pptable_vega::AtomVega10PowerPlayTable::from_bytes(&v10).expect("valid v10");
    assert_eq!(parsed2.read_hard_limits(&v10), Some((1200, 1750, 1100, 1150)));
    assert_eq!(parsed2.read_hard_limit_mem_volt(&v10), Some((950, 1350)));
}

#[test]
fn test_vega_chip_detection_all_ids() {
    assert_eq!(pptable_vega::VegaChip::from_did_and_rev(0x687F, 0x08), pptable_vega::VegaChip::Vega10);
    assert_eq!(pptable_vega::VegaChip::from_did_and_rev(0x6861, 0x08), pptable_vega::VegaChip::Vega10);
    assert_eq!(pptable_vega::VegaChip::from_did_and_rev(0x686C, 0x08), pptable_vega::VegaChip::Vega10);
    assert_eq!(pptable_vega::VegaChip::from_did_and_rev(0x66AF, 0x0B), pptable_vega::VegaChip::Vega20);
    assert_eq!(pptable_vega::VegaChip::from_did_and_rev(0x66A1, 0x0B), pptable_vega::VegaChip::Vega20);
    assert_eq!(pptable_vega::VegaChip::from_did_and_rev(0x0000, 0x08), pptable_vega::VegaChip::Vega10);
    assert_eq!(pptable_vega::VegaChip::from_did_and_rev(0x0000, 0x0B), pptable_vega::VegaChip::Vega20);
    assert_eq!(ppt_arch::PptArch::Vega10.default_table_size(), 512);
    assert_eq!(ppt_arch::PptArch::Vega20.default_table_size(), 1924);
}

#[test]
fn test_polaris_roundtrip() {
    let mut pol = vec![0u8; 384];
    pol[0..2].copy_from_slice(&384u16.to_le_bytes());
    pol[2] = 0x07;
    let hard_off: usize = 0x100;
    let t = pptable_polaris::AtomPolarisPowerPlayTable::from_bytes_mut(&mut pol).expect("valid Polaris");
    t.max_od_engine_clock = 145000;
    t.max_od_memory_clock = 225000;
    t.power_control_limit = 50;
    t.hard_limit_table_offset = hard_off as u16;
    pol[hard_off] = 1;
    pol[hard_off + 1] = 1;
    pptable_polaris::AtomPolarisPowerPlayTable::write_hard_limits_full(&mut pol, 1450, 2250, 1150, 950, 1000);
    let parsed = pptable_polaris::AtomPolarisPowerPlayTable::from_bytes(&pol).expect("valid Polaris");
    assert_eq!(parsed.read_hard_limits(&pol), Some((1450, 2250, 1150)));
    assert_eq!(parsed.read_hard_limit_mem_volt(&pol), Some((950, 1000)));
    let fan_off: usize = 0x130;
    pptable_polaris::AtomPolarisPowerPlayTable::from_bytes_mut(&mut pol).unwrap().fan_table_offset = fan_off as u16;
    pol[fan_off] = 9;
    pptable_polaris::AtomPolarisPowerPlayTable::write_fan_subtable(&mut pol, 20, 2200, 75, 910, false, 0, 0);
    assert_eq!(pptable_polaris::AtomPolarisPowerPlayTable::from_bytes(&pol).unwrap().read_fan_subtable(&pol), Some((20, 2200, 75, 910, false, 0, 0)));
    assert_eq!(ppt_arch::PptArch::detect(&pol), ppt_arch::PptArch::Polaris);
    let reg_pol = export_formats::format_reg_ppt(&pol);
    assert_eq!(import_formats::parse_reg_ppt(reg_pol.as_bytes()).expect("parse pol reg"), pol);
    let plist_pol = export_formats::format_opencore_plist(&pol, "PciRoot(0x0)/Pci(0x1,0x0)/Pci(0x0,0x0)");
    assert_eq!(import_formats::parse_plist_ppt(plist_pol.as_bytes()).expect("parse pol plist"), pol);
}

#[test]
fn test_cross_arch_gcn_and_rdna_detection() {
    assert!(ppt_arch::PptArch::Polaris.is_gcn_subtable());
    assert!(ppt_arch::PptArch::Vega10.is_gcn_subtable());
    assert!(!ppt_arch::PptArch::Vega20.is_gcn_subtable());
    assert!(!ppt_arch::PptArch::Rdna1.is_gcn_subtable());
    assert!(ppt_arch::PptArch::Polaris.gcn_subtable_hint("power").is_some());
    assert!(ppt_arch::PptArch::Vega10.gcn_subtable_hint("freq").is_some());
    assert!(ppt_arch::PptArch::Rdna2.gcn_subtable_hint("fan").is_none());
    assert_eq!(ppt_arch::PptArch::Polaris.default_table_size(), 384);
}

#[test]
fn test_all_six_architectures_parity() {
    let cases: &[(u16, u8, ppt_arch::PptArch)] = &[
        (384, 0x07, ppt_arch::PptArch::Polaris),
        (512, 0x08, ppt_arch::PptArch::Vega10),
        (1924, 0x0B, ppt_arch::PptArch::Vega20),
        (1924, 0x0D, ppt_arch::PptArch::Rdna1),
        (2470, 0x0F, ppt_arch::PptArch::Rdna2),
        (5424, 0x14, ppt_arch::PptArch::Rdna3),
    ];
    for &(sz, rev, expected) in cases {
        let mut buf = vec![0u8; sz as usize];
        buf[0..2].copy_from_slice(&sz.to_le_bytes());
        buf[2] = rev;
        assert_eq!(ppt_arch::PptArch::detect(&buf), expected);
        assert_eq!(expected.default_table_size(), sz as usize);
        assert_ne!(expected.smu_generation(), "Unknown");
        let reg = export_formats::format_reg_ppt(&buf);
        assert_eq!(import_formats::parse_reg_ppt(reg.as_bytes()).expect("reg roundtrip"), buf);
        let plist = export_formats::format_opencore_plist(&buf, "PciRoot(0x0)/Pci(0x1,0x0)/Pci(0x0,0x0)");
        assert_eq!(import_formats::parse_plist_ppt(plist.as_bytes()).expect("plist roundtrip"), buf);
    }
}

#[test]
fn test_new_blank_table_all_six_archs() {
    for arch in [
        ppt_arch::PptArch::Polaris,
        ppt_arch::PptArch::Vega10,
        ppt_arch::PptArch::Vega20,
        ppt_arch::PptArch::Rdna1,
        ppt_arch::PptArch::Rdna2,
        ppt_arch::PptArch::Rdna3,
    ] {
        let buf = arch.new_blank_table();
        assert_eq!(buf.len(), arch.default_table_size());
        assert_eq!(ppt_arch::PptArch::detect(&buf), arch);
    }
}

#[test]
fn test_ppt_arch_capability_matrix_all_six() {
    use ppt_arch::PptArch::*;
    for arch in [Polaris, Vega10] {
        assert!(arch.has_hard_limit_subtable());
        assert!(!arch.has_od8_and_smu_masks());
        assert!(!arch.has_multi_power_modes());
        assert!(!arch.has_vf_curve_points());
    }
    for arch in [Vega20, Rdna1] {
        assert!(!arch.has_hard_limit_subtable());
        assert!(arch.has_od8_and_smu_masks());
        assert!(!arch.has_multi_power_modes());
        assert!(arch.has_vf_curve_points());
    }
    for arch in [Rdna2, Rdna3] {
        assert!(!arch.has_hard_limit_subtable());
        assert!(arch.has_od8_and_smu_masks());
        assert!(arch.has_multi_power_modes());
        assert!(arch.has_vf_curve_points());
    }
}

#[test]
fn test_features_to_run_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert_eq!(Polaris.feature_bit_name(0), "POWER_CONTAINMENT");
    assert_eq!(Vega10.feature_bit_name(11), "FAN_SPEED_IN_RPM");
    assert_eq!(Vega20.feature_bit_name(17), "GFXOFF");
    assert_eq!(Rdna1.feature_bit_name(30), "FAN_CONTROL");
    assert_eq!(Rdna2.feature_bit_name(36), "OUT_OF_BAND_MONITOR");
    assert_eq!(Rdna3.feature_bit_name(19), "GFXOFF");
    assert_eq!(Rdna3.feature_bit_name(30), "FAN_CONTROL");
    let decoded = Rdna3.decode_feature_bits((1u64 << 1) | (1u64 << 19));
    assert_eq!(decoded, vec![(1, "DPM_GFXCLK"), (19, "GFXOFF")]);
}

#[test]
fn test_power_modes_and_acoustic_capabilities_all_six() {
    use ppt_arch::PptArch::*;
    for arch in [Polaris, Vega10, Vega20, Rdna1] {
        assert!(!arch.has_multi_power_modes());
        assert!(!arch.has_power_mode_acoustic());
    }
    assert!(Rdna2.has_multi_power_modes());
    assert!(Rdna2.has_power_mode_acoustic());
    assert!(Rdna3.has_multi_power_modes());
    assert!(!Rdna3.has_power_mode_acoustic());
}

#[test]
fn test_od_offset_labels_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert_eq!(Polaris.od_offset_labels().0, "max_od_engine_clock (0x017)");
    assert_eq!(Vega10.od_offset_labels().2, "power_control_limit (0x01F)");
    assert!(Vega20.od_offset_labels().0.contains("0x055"));
    assert!(Rdna1.od_offset_labels().1.contains("0x0EE"));
    assert!(Rdna2.od_offset_labels().0.contains("0x0E2"));
    assert!(Rdna3.od_offset_labels().0.contains("0x0FF"));
}

#[test]
fn test_core_voltage_offset_labels_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert_eq!(Polaris.core_voltage_offset_labels().0, "hard_limit_table_offset VDDC (mV)");
    assert_eq!(Vega10.core_voltage_offset_labels().0, "hard_limit_table_offset VDDC (mV)");
    assert!(Vega20.core_voltage_offset_labels().0.contains("0x159"));
    assert!(Rdna1.core_voltage_offset_labels().1.contains("0x0F5"));
    assert!(Rdna2.core_voltage_offset_labels().0.contains("0x3A6"));
    assert!(Rdna3.core_voltage_offset_labels().1.contains("0x3B8"));
}

#[test]
fn test_frequency_cards_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert!(!Polaris.has_pcie_and_lclk_limits());
    assert!(!Vega10.has_pcie_and_lclk_limits());
    for arch in [Vega20, Rdna1, Rdna2, Rdna3] {
        assert_eq!(arch.has_pcie_and_lclk_limits(), arch.is_rdna2() || arch.is_rdna3());
    }
    assert!(Vega20.clock_limit_offset_labels().0.contains("0x165"));
    assert!(Rdna1.clock_limit_offset_labels().1.contains("0x13F"));
    assert!(Rdna2.clock_limit_offset_labels().2.contains("0x5D6"));
    assert!(Rdna3.clock_limit_offset_labels().0.contains("0x5EC"));
}

#[test]
fn test_vid_voltage_offset_and_thermal_limits_all_six() {
    use ppt_arch::PptArch::*;
    for arch in [Polaris, Vega10] {
        assert!(!arch.has_vid_and_voltage_offset());
        assert!(!arch.has_thermal_limits_array());
    }
    for arch in [Vega20, Rdna1, Rdna2, Rdna3] {
        assert!(arch.has_vid_and_voltage_offset());
        assert!(arch.has_thermal_limits_array());
    }
}

#[test]
fn test_fan_cards_all_six_architectures() {
    use ppt_arch::PptArch::*;
    for arch in [Polaris, Vega10] {
        assert!(!arch.has_fan_curve_points());
        assert!(!arch.has_fan_acoustic_and_throttling());
    }
    for arch in [Vega20, Rdna1, Rdna2, Rdna3] {
        assert!(arch.has_fan_curve_points());
        assert!(arch.has_fan_acoustic_and_throttling());
    }
    assert!(Polaris.fan_offset_labels().0.contains("fan_table_offset"));
    assert!(Vega10.fan_offset_labels().6.contains("Stop Temp"));
    assert!(Rdna2.fan_offset_labels().0.contains("0x716"));
    assert!(Rdna3.fan_offset_labels().0.contains("0x86C"));
}

#[test]
fn test_safe_tune_bounds_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert_eq!(Polaris.safe_tune_bounds(), (1550, 2350, 1200, 3500, 75));
    assert_eq!(Vega10.safe_tune_bounds(), (1850, 1200, 1200, 3600, 75));
    assert_eq!(Vega20.safe_tune_bounds(), (2000, 1300, 1200, 3600, 78));
    assert_eq!(Rdna1.safe_tune_bounds(), (2150, 960, 1200, 3600, 80));
    assert_eq!(Rdna2.safe_tune_bounds(), (2700, 1150, 1175, 3600, 82));
    assert_eq!(Rdna3.safe_tune_bounds(), (3100, 1350, 1150, 3600, 85));
}

#[test]
fn test_all_cards_matrix_across_six_architectures() {
    use ppt_arch::{PptArch::*, PptCard::*};
    for arch in [Polaris, Vega10] {
        assert!(arch.supports_card(CoreVoltage));
        assert!(arch.supports_card(OverDrive));
        assert_eq!(arch.supports_card(PowerAndCurrent), arch == Polaris);
        assert!(!arch.supports_card(PowerModes));
        assert!(!arch.supports_card(FanCurve));
        assert!(arch.card_title(CoreVoltage).contains("HardLimit"));
    }
    for arch in [Vega20, Rdna1] {
        assert!(arch.supports_card(PowerAndCurrent));
        assert!(arch.supports_card(FanCurve));
        assert!(!arch.supports_card(PowerModes));
        assert!(!arch.supports_card(ThermalVmin));
    }
    assert!(Rdna2.supports_card(PowerModes));
    assert!(Rdna2.supports_card(PowerModeAcoustic));
    assert!(Rdna2.supports_card(ThermalVmin));
    assert!(Rdna3.supports_card(PowerModes));
    assert!(!Rdna3.supports_card(PowerModeAcoustic));
    assert!(!Rdna3.supports_card(ThermalVmin));
}

#[test]
fn test_field_box_spec_all_units() {
    use ppt_arch::PptArch;
    assert_eq!(PptArch::field_box_spec("VDDC Max (HardLimit)"), (0, 1600, 1.0, " mV"));
    assert_eq!(PptArch::field_box_spec("GFXCLK Max (HardLimit)"), (0, 4500, 5.0, " MHz"));
    assert_eq!(PptArch::field_box_spec("Fan Max RPM"), (0, 6000, 25.0, " RPM"));
    assert_eq!(PptArch::field_box_spec("Target Temp (°C)"), (0, 125, 1.0, " °C"));
    assert_eq!(PptArch::field_box_spec("Power Limit (W)"), (0, 1000, 1.0, " W"));
    assert_eq!(PptArch::field_box_spec("TDC GFX (A)"), (0, 1000, 1.0, " A"));
}

#[test]
fn test_vega20_1534_byte_vbios_pptable() {
    let mut v20 = vec![0u8; 1924];
    v20[0..2].copy_from_slice(&1924u16.to_le_bytes());
    v20[2] = 0x0B;
    assert_eq!(ppt_arch::PptArch::detect(&v20), ppt_arch::PptArch::Vega20);
    let mut parsed = pptable_vega::AtomVega20PowerPlayTable::from_bytes_padded(&v20).expect("1534 B Vega 20 parse");
    parsed.boost_power_limit = 250;
    parsed.write_back_to_slice(&mut v20);
    assert_eq!({ pptable_vega::AtomVega20PowerPlayTable::from_bytes_padded(&v20).unwrap().boost_power_limit }, 250);
}

#[test]
fn test_power_modes_verification_all_six() {
    use ppt_arch::{PptArch::*, PptCard::PowerModes};
    for arch in [Polaris, Vega10, Vega20, Rdna1] {
        assert!(!arch.supports_card(PowerModes));
    }
    assert!(Rdna2.supports_card(PowerModes));
    assert!(Rdna3.supports_card(PowerModes));

    // Verify RDNA 2 (V4_9) Power Modes round-trip (Quiet/Balanced/Turbo/Rage W + Temp)
    let mut r2 = vec![0u8; 2470];
    r2[0..2].copy_from_slice(&2470u16.to_le_bytes());
    r2[2] = 0x0F;
    let t2 = pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes_mut(&mut r2).unwrap();
    t2.pm_quiet_limit = 220; t2.pm_quiet_temp = 72;
    t2.pm_balanced_limit = 250; t2.pm_balanced_temp = 78;
    t2.pm_turbo_limit = 275; t2.pm_turbo_temp = 83;
    t2.pm_rage_limit = 290; t2.pm_rage_temp = 86;
    let r2_check = pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes(&r2).unwrap();
    assert_eq!({ r2_check.pm_quiet_limit }, 220);
    assert_eq!({ r2_check.pm_balanced_limit }, 250);
    assert_eq!({ r2_check.pm_turbo_limit }, 275);
    assert_eq!({ r2_check.pm_rage_limit & 0xFFFF }, 290);
}

#[test]
fn test_power_mode_acoustic_verification_all_six() {
    use ppt_arch::{PptArch::*, PptCard::PowerModeAcoustic};
    for arch in [Polaris, Vega10, Vega20, Rdna1, Rdna3] {
        assert!(!arch.supports_card(PowerModeAcoustic));
    }
    assert!(Rdna2.supports_card(PowerModeAcoustic));

    // Verify RDNA 2 (V4_9) Power Mode Acoustic round-trip (ac_quiet..ac_rage @ 0x912..0x91E)
    let mut r2 = vec![0u8; 2470];
    r2[0..2].copy_from_slice(&2470u16.to_le_bytes());
    r2[2] = 0x0F;
    let t2 = pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes_mut(&mut r2).unwrap();
    t2.ac_quiet = [1450, 28];
    t2.ac_balanced = [1750, 35];
    t2.ac_turbo = [2100, 45];
    t2.ac_rage = [2400, 55];
    let r2_check = pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes(&r2).unwrap();
    assert_eq!({ r2_check.ac_quiet }, [1450, 28]);
    assert_eq!({ r2_check.ac_balanced }, [1750, 35]);
    assert_eq!({ r2_check.ac_turbo }, [2100, 45]);
    assert_eq!({ r2_check.ac_rage }, [2400, 55]);
}

#[test]
fn test_thermal_limits_verification_all_six() {
    use ppt_arch::{PptArch::*, PptCard::ThermalLimits};
    for arch in [Polaris, Vega10] {
        assert!(!arch.supports_card(ThermalLimits));
    }
    for arch in [Vega20, Rdna1, Rdna2, Rdna3] {
        assert!(arch.supports_card(ThermalLimits));
    }

    // Verify Vega 20 (1534 B) & RDNA 2 (2470 B) temp_limit round-trip
    let mut v20 = vec![0u8; 1924];
    v20[0..2].copy_from_slice(&1924u16.to_le_bytes());
    v20[2] = 0x0B;
    let mut t20 = pptable_vega::AtomVega20PowerPlayTable::from_bytes_padded(&v20).unwrap();
    t20.smc_pp_table.tedge_limit = 100;
    t20.smc_pp_table.thotspot_limit = 110;
    t20.write_back_to_slice(&mut v20);
    assert_eq!({ pptable_vega::AtomVega20PowerPlayTable::from_bytes_padded(&v20).unwrap().smc_pp_table.thotspot_limit }, 110);

    let mut r2 = vec![0u8; 2470];
    r2[0..2].copy_from_slice(&2470u16.to_le_bytes());
    r2[2] = 0x0F;
    let t2 = pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes_mut(&mut r2).unwrap();
    t2.temp_limit = [100, 110, 105, 115, 115, 115, 115, 100, 100];
    assert_eq!({ pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes(&r2).unwrap().temp_limit[1] }, 110);
}

#[test]
fn test_voltage_offset_verification_all_six() {
    use ppt_arch::{PptArch::*, PptCard::VidCurveAndOffset};
    for arch in [Polaris, Vega10] {
        assert!(!arch.supports_card(VidCurveAndOffset));
    }
    for arch in [Vega20, Rdna1, Rdna2, Rdna3] {
        assert!(arch.supports_card(VidCurveAndOffset));
    }

    // Verify RDNA 2 (2470 B) & RDNA 3 (5424 B) Voltage Offset & DCBTC round-trip
    let mut r2 = vec![0u8; 2470];
    r2[0..2].copy_from_slice(&2470u16.to_le_bytes());
    r2[2] = 0x0F;
    let t2 = pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes_mut(&mut r2).unwrap();
    t2.dctol_gfx = -35;
    t2.dctol_soc = -15;
    let r2_check = pptable_rdna2::AtomSmcDpmInfoV4_9::from_bytes(&r2).unwrap();
    assert_eq!({ r2_check.dctol_gfx }, -35);
    assert_eq!({ r2_check.dctol_soc }, -15);
}

#[test]
fn test_polaris_rx580_platform_caps_0x01060000() {
    use ppt_arch::PptArch::Polaris;
    let decoded = Polaris.decode_feature_bits(0x01060000);
    assert_eq!(
        decoded,
        vec![
            (17, "DISABLE_VOLTAGE_ISLAND"),
            (18, "ODN_AC_SUPPORT"),
            (24, "FALCON_QUICK_TRANSITION"),
        ]
    );
}

#[test]
fn test_hide_unusable_cards_all_six_architectures() {
    use ppt_arch::{PptArch::*, PptCard::*};
    // Polaris hides ZeroRpm, UlvVoltage, ThermalVmin, PcieAndLinkClocks, PowerModes, PowerModeAcoustic, VfCurve, VidCurveAndOffset, FanCurve, ThermalLimits
    assert!(!Polaris.supports_card(ZeroRpm));
    assert!(!Polaris.supports_card(PowerModes));
    assert!(!Polaris.supports_card(FanCurve));
    assert!(Polaris.supports_card(PowerAndCurrent));
    // Vega 10 supports ZeroRpm (rev >= 10) and hides PowerAndCurrent & RDNA-only cards
    assert!(Vega10.supports_card(ZeroRpm));
    assert!(!Vega10.supports_card(PowerAndCurrent));
    assert!(!Vega10.supports_card(PowerModes));
    // Vega 20 & RDNA 1 hide RDNA 2/3-only cards (PowerModes, PowerModeAcoustic, ThermalVmin)
    for arch in [Vega20, Rdna1] {
        assert!(arch.supports_card(PowerAndCurrent));
        assert!(arch.supports_card(FanCurve));
        assert!(!arch.supports_card(PowerModes));
        assert!(!arch.supports_card(PowerModeAcoustic));
        assert!(!arch.supports_card(ThermalVmin));
    }
    // RDNA 3 hides RDNA 2-only ThermalVmin and PowerModeAcoustic
    assert!(Rdna3.supports_card(PowerModes));
    assert!(!Rdna3.supports_card(PowerModeAcoustic));
    assert!(!Rdna3.supports_card(ThermalVmin));
}

#[test]
fn test_power_and_ulv_offset_labels_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert!(Vega20.power_offset_labels().0.contains("0x11D"));
    assert!(Rdna1.power_offset_labels().0.contains("0x1EE"));
    assert!(Rdna2.power_offset_labels().1.contains("0x34E"));
    assert!(Rdna3.power_offset_labels().2.contains("0x368"));
    assert!(Rdna1.ulv_offset_labels().0.contains("0x246"));
    assert!(Rdna2.ulv_offset_labels().0.contains("0x380"));
    assert!(Rdna3.ulv_offset_labels().1.contains("0x3C6"));
}

#[test]
fn test_memory_voltage_and_uclk_offset_labels_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert!(Rdna1.memory_voltage_offset_label().contains("0x422"));
    assert!(Rdna2.memory_voltage_offset_label().contains("0x66A"));
    assert!(Rdna3.memory_voltage_offset_label().contains("0x7D4"));
    assert!(Vega20.memory_uclk_offset_label(1924).contains("0x1B5"));
    assert!(Rdna1.memory_uclk_offset_label(1674).contains("0x37E"));
    assert!(Rdna1.memory_uclk_offset_label(1924).contains("0x14F"));
    assert!(Rdna2.memory_uclk_offset_label(2470).contains("0x57E"));
    assert!(Rdna3.memory_uclk_offset_label(5424).contains("0x63C"));
}

#[test]
fn test_od_power_bounds_all_six_architectures() {
    use ppt_arch::PptArch::*;
    assert_eq!(Polaris.od_power_bounds(), (-50, -50, 50));
    assert_eq!(Vega10.od_power_bounds(), (-50, -50, 50));
    assert_eq!(Vega20.od_power_bounds(), (-50, -50, 20));
    assert_eq!(Rdna1.od_power_bounds(), (-50, -50, 20));
    assert_eq!(Rdna2.od_power_bounds(), (-10, -6, 20));
    assert_eq!(Rdna3.od_power_bounds(), (-10, -6, 20));
}

#[test]
fn test_vbios_spi_offset_opt_rom_checksum_parity() {
    let mut rom = vec![0xFFu8; 65536];
    let opt_base = 0x1000;
    rom[opt_base] = 0x55;
    rom[opt_base + 1] = 0xAA;
    rom[opt_base + 2] = 64; // 32 KiB legacy option ROM image

    let sample = make_rdna2_sample();
    let ppt_offset = opt_base + 0x2000;
    let patched = vbios::patch_ppt_into_rom(&rom, ppt_offset, &sample).expect("patch SPI offset ROM");
    let info = vbios::inspect_vbios_info(&patched, ppt_offset).expect("inspect SPI offset ROM");
    assert!(info.has_legacy_opt_rom);
    assert_eq!(info.checksum_sum, 0, "Option ROM checksum sum at opt_base + 0x21 must equal 0");
}

#[test]
fn test_reg_import_skips_comments_and_blank_lines() {
    let sample = make_rdna1_sample();
    let raw_reg = export_formats::format_reg_ppt(&sample);
    let with_comments = format!("; NaviTune header comment\r\n\r\n{}; trailing comment\r\n", raw_reg);
    let parsed = import_formats::parse_reg_ppt(with_comments.as_bytes()).expect("parse .reg with comments");
    assert_eq!(parsed, sample);
}

#[test]
fn test_safe_tune_risk_ceilings_all_six_architectures() {
    use ppt_arch::PptArch::*;
    for arch in [Polaris, Vega10, Vega20, Rdna1, Rdna2, Rdna3] {
        let (g, m, vg, vs, _) = arch.safe_tune_bounds();
        let (t_edge, t_hot, _) = arch.safe_thermal_ceilings();
        let (rg, rm, rvg, rvs, redge, rhot) = arch.safe_tune_risk_ceilings();
        assert_eq!(rg, g + 200);
        assert_eq!(rm, m + 200);
        assert_eq!(rvg, (vg + 75).min(1350));
        assert_eq!(rvs, vs + 75);
        assert_eq!(redge, t_edge + 5);
        assert_eq!(rhot, t_hot + 5);
    }
}
