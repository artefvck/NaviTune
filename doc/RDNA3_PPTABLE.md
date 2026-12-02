# RDNA 3 PowerPlayTable Layout (`SMU 13.0`, `V4_12`, Navi 31 / 32 / 33)

Verified directly against `src/arch/rdna3.rs` (`AtomSmcDpmInfoV4_12`, `5,424 bytes`) and factory VBIOS images (`Navi31.rom` RX 7900 XTX, `Navi32.rom` RX 7800 XT, `Navi33.rom` RX 7600).

- **Struct**: `AtomSmcDpmInfoV4_12` (`5,424 bytes` / `0x1530`)
- **Verified Compile-Time Assertions**: `10` fields checked via `offset_of!`

## Architecture Notes

- Uses `AtomSmcDpmInfoV4_12` (`format_revision` `0x14` for Navi 31/32, `0x15` for Navi 32, `0x16` for Navi 33) with 64-bit `features_to_run` (`0x344`) and 20-byte `od_feature_flags[0..20]` (`0x0DF`).
- Uses AVFS per-die fused V/F curves (`min_voltage_gfx` / `max_voltage_gfx` at `0x3B4..0x3B8`, scaled `mV * 4`).
- Supports dynamic SMU 13.0 `Power Modes` while hiding RDNA 2-only `Thermal Vmin` and `Power Mode Acoustic`.
- **Navi 33 (`format_revision >= 0x16`) Alternate Offsets**: Resolves `freq_gfx_min` from `0x694` (`500 MHz` when `0x5EC` is `255 < 500`) and `fan_target_temp` from `0x886` (`100 °C` when `0x878` is `18 < 40`).

## Verified Binary Offset Map (`Navi 31` / `Navi 32` / `Navi 33`)

| Offset | Struct Field | Rust Type | Navi 31 (`7900 XTX`) | Navi 32 (`7800 XT`) | Navi 33 (`7600`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `0x000` | `header` (`AtomCommonTableHeader`) | `5 B` | `5424 B, 0x14.00.03` | `5424 B, 0x14.00.03` | `5424 B, 0x16.00.03` |
| `0x0DF` | `od_feature_flags[0..20]` | `[u8; 20]` | 20 OD8 feature flags | 20 OD8 feature flags | 20 OD8 feature flags |
| `0x0FF` | `od_gfx_max` / `od_gfx_max_2` | `[u32; 2]` | OD GFX Max (MHz) | OD GFX Max (MHz) | OD GFX Max (MHz) |
| `0x107` | `od_mem_max` / `od_mem_max_2` | `[u32; 2]` | OD Mem Max (MHz) | OD Mem Max (MHz) | OD Mem Max (MHz) |
| `0x10F` | `od_pwr_max` | `u32` | OD Power Max (`+%`) | OD Power Max (`+%`) | OD Power Max (`+%`) |
| `0x113` | `od_fan_max` / `od_acoustic_max` | `[u32; 2]` | OD Fan / Acoustic Max | OD Fan / Acoustic Max | OD Fan / Acoustic Max |
| `0x11B` | `od_temp_target` / `od_temp_max` | `[u32; 2]` | OD Temp Target / Max | OD Temp Target / Max | OD Temp Target / Max |
| `0x1FF` | `od_gfx_min` / `od_gfx_min_2` | `[u32; 2]` | OD GFX Min (MHz) | OD GFX Min (MHz) | OD GFX Min (MHz) |
| `0x207` | `od_mem_min` / `od_mem_min_2` | `[u32; 2]` | OD Mem Min (MHz) | OD Mem Min (MHz) | OD Mem Min (MHz) |
| `0x20F` | `od_pwr_min` | `u32` | OD Power Min (`-%`) | OD Power Min (`-%`) | OD Power Min (`-%`) |
| `0x213` | `od_fan_min` / `od_acoustic_min` | `[u32; 2]` | OD Fan / Acoustic Min | OD Fan / Acoustic Min | OD Fan / Acoustic Min |
| `0x340` | `smc_pptable_if_version` | `u32` | `0x00000027` | `0x0000002C` | `0x00000027` |
| `0x344` | `features_to_run` | `u64` | `0x0003EBB871FFFFFF` | `0x0003EBBC71FFFFFF` | `0x0001A3BD71FFFFFF` |
| `0x350` | `socket_power_limit_ac` / `ac_2` | `[u16; 2]` | `291 W` / `1200 W` | `212 W` / `1200 W` | `130 W` / `156 W` |
| `0x366` | `tdc_limit_gfx` / `soc` / `mem` | `[u16; 3]` | `448 A` / `82 A` / `86 A` | `304 A` / `93 A` / `35 A` | `128 A` / `27 A` / `0 A` |
| `0x372` | `temp_limit[0..9]` | `[u16; 9]` | `[100, 110, 110, 110, 108, ...]` | `[100, 110, 110, 110, 108, ...]` | `[110, 110, 0, 0, 108, ...]` |
| `0x3A4` | `throttler_policy` | `u32` | `0x0003E3F2` (11/19) | `0x0043E3F2` (11/19) | `0x00036132` (7/19) |
| `0x3B4` | `min/max_voltage_gfx` (`mV * 4`) | `[u16; 2]` | `1150..1200 mV` | `1150..1200 mV` | `1200..1150 mV` |
| `0x3B8` | `min/max_voltage_soc` (`mV * 4`) | `[u16; 2]` | `1150..1200 mV` | `1150..1200 mV` | `1200..1300 mV` |
| `0x3C4` | `ulv_voltage_vmin_gfx` / `soc` (`mV * 4`) | `[u16; 2]` | `700 mV` / `700 mV` | `700 mV` / `700 mV` | `675 mV` / `725 mV` |
| `0x5EC` | `freq_gfx_min` / `freq_gfx_max` (`0x694` N33) | `[u16; 2]` | `500..3218 MHz` | `500..2675 MHz` | `500 (0x694)..2900 MHz` |
| `0x60E` | `freq_soc_max` | `u16` | `2934 MHz` | `2934 MHz` | `2934 MHz` |
| `0x62C` | `freq_fclk_min` / `freq_fclk_max` | `[u16; 2]` | `500..1500 MHz` | `300..1500 MHz` | `418..1280 MHz` |
| `0x63C` | `freq_uclk[0..3]` | `[u16; 4]` | `[97, 457, 773, 1250] MHz` | `[97, 457, 773, 1219] MHz` | `[97, 457, 773, 1125] MHz` |
| `0x7D4` | `mem_vddci[0..3]` (`mV * 4`) | `[u16; 4]` | `[675, 700, 750, 800] mV` | `[675, 700, 750, 800] mV` | `[675, 800, 850, 900] mV` |
| `0x7DC` | `mem_mvdd[0..3]` (`mV * 4`) | `[u16; 4]` | `[1250, 1350, 1350, 1350] mV` | `[1250, 1350, 1350, 1350] mV` | `[1250, 1250, 1350, 1350] mV` |
| `0x810` | `pcie_gen_speed[0..2]` | `[u8; 3]` | `[0, 1, 3]` (Gen 1/2/4) | `[0, 1, 3]` (Gen 1/2/4) | `[0, 3, 3]` (Gen 1/4/4) |
| `0x813` | `pcie_lane_count[0..2]` | `[u8; 3]` | `[1, 3, 6]` (x1/x4/x16) | `[1, 3, 6]` (x1/x4/x16) | `[1, 4, 4]` (x1/x8/x8) |
| `0x816` | `lclk_freq[0..2]` | `[u16; 3]` | `[78, 156, 623] MHz` | `[78, 156, 623] MHz` | `[81, 306, 306] MHz` |
| `0x81E` | `fan_stop_temp` | `u16` | `55 °C` | `55 °C` | `50 °C` |
| `0x838` | `fan_start_temp` | `u16` | `70 °C` | `70 °C` | `65 °C` |
| `0x86A` | `fan_throttling_rpm` | `u16` | `4900 RPM` | `4900 RPM` | `0 RPM` |
| `0x86C` | `fan_pwm_min` | `u16` | `23 %` | `20 %` | `30 %` |
| `0x86E` | `fan_acoustic_limit` | `u16` | `1700 RPM` | `2200 RPM` | `1500 RPM` |
| `0x870` | `fan_max_rpm` / `fan_max_rpm_2` | `[u16; 2]` | `3000 / 3000 RPM` | `2450 / 3100 RPM` | `2500 / 3000 RPM` |
| `0x876` | `fan_target_gfx_clock` | `u16` | `500 MHz` | `500 MHz` | `500 MHz` |
| `0x878` | `fan_target_temp` (`0x886` N33) | `u16` | `1010` (`101.0 °C` / `90 °C` @ `0x886`) | `1010` (`101.0 °C` / `90 °C` @ `0x886`) | `100 °C` (`@ 0x886`) |
| `0x87C` | `fan_zero_rpm_enable` | `u8` | `1` (Enabled) | `1` (Enabled) | `1` (Enabled) |
