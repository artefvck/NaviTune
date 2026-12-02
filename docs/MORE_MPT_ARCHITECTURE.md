# NaviTune — More (MPT) Architecture & Verified Binary Offset Map

This document summarizes the binary offset reverse-engineering findings, the zero-hardcode SMU layout abstraction (`MptArchLayout` in `src/arch/detect.rs`), and the two-way synchronization between the **More (MPT)** sub-tab, primary editor tabs (**Power**, **Curve**, **Safe Tune**, **Advance**), and the **CLI** (`--inspect`, `--dump-all`, `--diff`, `--audit`).

---

## 1. Design Principles & Architecture

1. **Zero Hardcoded Offsets in the UI Layer**:
   - All UI modules (`src/tabs/more.rs`, `src/tabs/more_power_settings.rs`, `src/tabs/more_throttler.rs`) contain **zero hardcoded hex offset literals** (`0x...`).
   - All field offsets, array counts, and valid bitmasks are centralized in `PptArch::mpt_layout(&self, buf: &[u8]) -> MptArchLayout` inside `src/arch/detect.rs` using `core::mem::offset_of!`.
2. **Two-Way Synchronization (`raw_buffer` <-> `PowerPlayApp`)**:
   - Edits made inside the **More** modal windows write directly to `self.raw_buffer` and invoke `self.sync_raw_to_app_fields()` while preserving `baseline_buffer` and `baseline_gen`.
   - Shared fields (`power_limit_w`, `tdc_gfx`, `tdc_soc`, `static_off_a/b/c`, `smu_features[22]`) invoke `self.sync_fields_to_buffer()` so changes immediately reflect across the **Power**, **Curve**, **Safe Tune**, and **Advance** tabs.

---

## 2. Six-Architecture AMD GPU Support Matrix

| Architecture | SMU Gen | Struct / Size | Power & TDC (`MptPowerLayout`) | `ThrottlerPolicy` | `DebugOverrides` | Curve / DFLL / ULV (`MptDfllCurveLayout` / `MptLegacyCurveLayout`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **RDNA 3** (`Navi 31/32/33`) | SMU 13.0 | `AtomSmcDpmInfoV4_12` (5,424 B) | `PPT0..1 @ 0x350`, `TDC GFX/Soc @ 0x366` | `0x3A4` (`u32`, mask `0x000F_FFFE`) | — | `ULV Vmin GFX/Soc @ 0x3C4` + `AVFS Static Offset` |
| **RDNA 2** (`Navi 21/22/23/24`) | SMU 11.0 | `AtomSmcDpmInfoV4_9` (2,470 / 2,690 B) | `PPT0..3 @ 0x32E` + `Tau @ 0x336`, `TDC @ 0x34E` + `Tau @ 0x352` | `0x38E` (`u32`, mask `0x000F_FFFE`) | `0x826` (`u32`, mask `0x7FFF`) | Full `PerPartDroop` (`0x5EA`), `Vset` (`0x382`), `dBtcGb` (`0x736`), `AgingGb` (`0x772`), `VC_BTC` (`0x80E`) |
| **RDNA 1** (`Navi 10/12/14`) | SMU 11.0 | `Rdna1ParsedState` (1,674 B) & `V4_5` (1,924 B) | `PPT0..3` + `Tau`, `TDC GFX/Soc` (`+ Tau` on 1924 B) | `inner + 0x050` (`u32`, 1674 B) | — | `ULV Vmin GFX/Soc @ inner + 0x064` (`LoadLineSlope` & `ULV Offset` on 1924 B) + `AVFS Static Offset` |
| **Vega 20** (`Radeon VII`) | SMU 11.0 | `AtomVega20PowerPlayTable` (1,924 / 1,534 B) | `PPT0..3 @ 0x11D` + `Tau @ 0x125`, `TDC @ 0x13D` + `Tau @ 0x141` | — | — | `LoadLineSlope @ 0x149`, `ULV Offset @ 0x14D`, `ULV Vmin @ 0x155` + `AVFS Static Offset` |
| **Vega 10** (`RX Vega 56/64`) | SMU 9.0 | `AtomVega10PowerPlayTable` (512 B) | `PowerTune SubTable` (`MaxPwr` & `TDC`) | — | — | `ulv_voltage_offset @ 0x021` (mV) |
| **Polaris** (`RX 460..590`) | SMU 8.0 | `AtomPolarisPowerPlayTable` (384 B) | `PowerTune SubTable` (`MaxPwr` & `TDC`) | — | — | `ulv_voltage_offset @ 0x021` (mV) |

---

## 3. Verified RDNA 2 Binary Offset Map (`AtomSmcDpmInfoV4_9`, 2,470 Bytes)

Verified directly against factory VBIOS images (`Navi21.rom`, `Navi22.rom`, `Navi23.rom`) and MorePowerTool tables (`stable.mpt`):

| PPTable Offset | Size | Type | Field Name | Notes & Scaling |
| :--- | :--- | :--- | :--- | :--- |
| `0x32E..0x336` | 8 B | `[u16; 4]` | `socket_power_limit_ac[0..3]` | `PPT0`..`PPT3` in Watts (`W`) |
| `0x336..0x33E` | 8 B | `[u16; 4]` | `socket_power_limit_ac_tau[0..3]` | PPT integration time constants in `ms` |
| `0x34E..0x352` | 4 B | `[u16; 2]` | `tdc_limit_gfx`, `tdc_limit_soc` | TDC current limits in Amperes (`A`) |
| `0x352..0x356` | 4 B | `[u16; 2]` | `tdc_limit_tau_gfx`, `tdc_limit_tau_soc` | TDC integration time constants in `ms` |
| `0x382..0x38C` | 10 B | `[u16; 5]` | `per_part_droop_vset_gfx[0..4]` | Scaled `mV * 4` (e.g., `[750, 850, 950, 1050, 1200] mV`) |
| `0x38E..0x392` | 4 B | `u32` | `throttler_policy` | Active bits `1..19` (`0x0000380C` = `TEMP_HOTSPOT`, `TEMP_MEM`, `TDC_GFX`, `TDC_SOC`, `PPT0`) |
| `0x5E6` | 1 B | `u8` | `gfxclk_source` | `0 = DFLL` (RDNA 2 default), `1 = PLL` |
| `0x5EA..0x626` | 60 B | `[[f32; 3]; 5]` | `per_part_droop_model[0..4]` | 5 bins of quadratic `(a, b, c)` coefficients (`GHz -> V`) |
| `0x736..0x742` | 12 B | `[f32; 3]` | `dbtc_gb_gfx_pll` | Quadratic guardband `(a, b, c)` for GFX PLL |
| `0x742..0x74E` | 12 B | `[f32; 3]` | `dbtc_gb_gfx_dfll` | Quadratic guardband `(a, b, c)` for GFX DFLL |
| `0x74E..0x75A` | 12 B | `[f32; 3]` | `static_volt_gfx` | Static GFX V/F curve `(a, b, c)` (**Curve** tab) |
| `0x75A..0x766` | 12 B | `[f32; 3]` | `dbtc_gb_soc` | Quadratic guardband `(a, b, c)` for Soc |
| `0x766..0x772` | 12 B | `[f32; 3]` | `static_volt_soc` | Static Soc V/F curve `(a, b, c)` (**Curve** tab) |
| `0x772..0x782` | 16 B | `[[f32; 2]; 2]` | `aging_gb_override_gfx / soc` | Linear `(m, b)` AgingGb overrides for GFX & Soc |
| `0x782..0x7AA` | 40 B | `[f32; 10]` | `aging_gb_table_freq / volt` | Factory 5-point frequency (`GHz`) & voltage (`V`) aging table |
| `0x7AA..0x7C2` | 24 B | `[[f32; 3]; 2]` | `static_volt_offset_gfx / soc` | AVFS Static Offset `(a, b, c)` (`GHz -> V`) |
| `0x80E` | 1 B | `u8` | `btc_gb_gfx_dfll_model` | `0 = PerPart piece-wise linear`, `1 = piece-wise linear`, `2 = quadratic`, `3 = fused piece-wise` |
| `0x80F` | 1 B | `u8` | `vc_btc_enabled` | `0 = Disabled`, `1 = Enabled` |
| `0x810..0x816` | 6 B | `[u16; 3]` | `vmin_t0`, `fixed_vmin_aging_offset`, `vmin_to_psm_deg_gb` | Scaled `mV * 4` (`0.25 mV` precision, e.g., `50 -> 12.50 mV`) |
| `0x816..0x826` | 16 B | `[f32; 4]` | `psm_a`, `psm_b`, `vmin_a`, `vmin_b` | Float `GHz -> V` coefficients for VC BTC |
| `0x826..0x82A` | 4 B | `u32` | `debug_overrides` | Bits `0..14` (`0x7FFF`); bit `13` (`DISABLE_VCN_PG`) syncs two-way with `smu_features[22]` (`VCN_PG`) |

---

## 4. CLI & Audit Integration

All offsets above are registered in `collect_native_struct_entries()` (`src/tabs/native_offset.rs`) and automatically inspected across CLI and GUI audit workflows:

```bash
# 1. Dump full table parameters & verified offset map (including VBIOS offsets)
navitune --dump-all target/stable.mpt

# 2. Verify byte-to-struct parity and ROM checksum integrity
navitune --audit target/Navi23.rom

# 3. Compare any two files (.rom / .bin / .mpt / .plist / .reg) byte-for-byte
navitune --diff target/Navi23.rom edited_navi23.rom
```
