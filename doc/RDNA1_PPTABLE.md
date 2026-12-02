# RDNA 1 PowerPlayTable Layout (`SMU 11.0`, `V4_5` & Compact `1674 B`, Navi 10 / 12 / 14)

Verified directly against `src/arch/rdna1.rs` (`AtomSmcDpmInfoV4_5` `1,924 B` & `Rdna1ParsedState` `1,674 B`) and factory VBIOS images (`RX5700XT.Navi10.223685.rom`, `RX5600XT.Navi10.222591.rom`, `Sapphire.RX5500XT.8192.191211_1.rom`, `AMD.RadeonProW5500.8192.191230.rom`).

- **Structs**: `AtomSmcDpmInfoV4_5` (`1,924 bytes`) & `Rdna1ParsedState` (`1,674 bytes` compact VBIOS layout)
- **Verified Compile-Time Assertions**: `21` fields checked via `offset_of!` on `AtomSmcDpmInfoV4_5`

## Architecture Notes

- Supports both standard `1,924-byte` `AtomSmcDpmInfoV4_5` (`rev 0x0C` / `0x0D`) tables and `1,674-byte` compact VBIOS tables where an outer OverDrive wrapper (`outer_sz = 0x01E2` stored at `0x005..0x007`) precedes the inner SMU DPM table (`0x01E2..0x0488`).
- Supports `Core Voltage`, `Memory Voltage`, `ULV Voltage`, `Power & Current`, `Clock Limits`, `Memory DPM`, `V/F Curve`, `Voltage Offset`, `Fan Settings & Limits`, `Fan Curve`, and `Thermal Limits`, plus `ThrottlerPolicy` (`inner + 0x050`) in the **More (MPT)** tab and CLI (`--dump-all` / `--audit`).
- Hides RDNA 2/3-only cards (`Power Modes`, `Power Mode Acoustic`, `Thermal Vmin`, `PCIe & Link Clocks`) via `PptArch::Rdna1`.

## Verified Binary Offset Map — Standard `1,924 B` (`AtomSmcDpmInfoV4_5`)

| Offset | Struct Field | Rust Type | Notes & Scaling |
| :--- | :--- | :--- | :--- |
| `0x000` | `header` (`AtomCommonTableHeaderR1`) | `5 B` | `size = 1924 B`, `rev = 0x0C` / `0x0D` |
| `0x02F` / `0x063` | `od_settings_max` / `od_settings_min` | `[u32; 13]` | OverDrive GFX, Mem, Power (`%`), Fan & Acoustic RPM bounds |
| `0x09B` | `od_feature_flags[0..16]` | `[u8; 16]` | OverDrive 8 feature capability flags |
| `0x0AB` | `smc_version` | `u32` | SMU 11.0 PPTable interface version |
| `0x0AF` | `features_to_run` | `u64` | 64-bit SMU feature bitmask (`VCN_PG` = Bit `19` / `22`) |
| `0x0B7` | `socket_power_limit_ac[0..3]` | `[u16; 4]` | `PPT0`..`PPT3` socket power limits (`W`) |
| `0x0BF` | `socket_power_limit_ac_tau[0..3]` | `[u16; 4]` | PPT integration time constants (`ms`) |
| `0x0D7` / `0x0D9` | `tdc_limit_gfx` / `tdc_limit_soc` | `[u16; 2]` | TDC current limits (`A`) |
| `0x0DF` / `0x0E1` | `vddci_max` / `mvdd_max` | `[u16; 2]` | Single-rail memory voltages (`mV * 4`) |
| `0x0E3` / `0x0E5` | `load_line_slope_gfx` / `soc` | `[u16; 2]` | Load-line droop slopes |
| `0x0E7` / `0x0E9` | `ulv_voltage_offset_soc` / `gfx` | `[i16; 2]` | ULV signed voltage offsets (`mV * 4`) |
| `0x0EF` / `0x0F1` | `min_voltage_ulv_gfx` / `soc` | `[u16; 2]` | ULV voltage floors (`mV * 4`) |
| `0x0F3..0x0FB` | `min/max_voltage_gfx` / `soc` | `[u16; 4]` | Core GFX & Soc voltage limits (`mV * 4`) |
| `0x0FF` | `freq_table_gfx[0..15]` | `[u16; 16]` | GFX DPM clock table (`MHz`) |
| `0x13F` | `freq_table_socclk[0..7]` | `[u16; 8]` | SOCCLK DPM clock table (`MHz`) |
| `0x14F` | `freq_table_uclk[0..3]` | `[u16; 4]` | Memory UCLK DPM `0..3` frequencies (`MHz`) |
| `0x197` | `freq_table_fclk[0..7]` | `[u16; 8]` | Infinity Fabric FCLK DPM table (`MHz`) |
| `0x66B` | `temp_limit[0..6]` | `[u16; 7]` | `Edge`, `Hotspot`, `Mem`, `VR_GFX`, `VR_Mem0/1`, `VR_Soc` (`°C`) |
| `0x679` / `0x67B` | `fan_stop_temp` / `fan_start_temp` | `[u16; 2]` | Zero RPM stop & start thresholds (`°C`) |
| `0x68B..0x697` | `fan_pwm_min`..`fan_zero_rpm_enable` | `13 B` | Fan PWM min (`%`), Acoustic/Throttling/Max RPM, Target Temp/GFX, ZeroRPM |

## Verified Binary Offset Map — Compact `1,674 B` RDNA 1 VBIOS (`outer_sz = 0x01E2`)

Verified directly against `RX 5700 XT` (`0xCADE`), `RX 5600 XT` (`0xCC8C`), and `RX 5500 XT` (`0xCA78`):

| Offset | Field | Rust Type | RX 5700 XT | RX 5600 XT | RX 5500 XT |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `0x000` / `0x005` | `size` / `outer_sz` | `u16` / `u16` | `1674 B` / `0x01E2` | `1674 B` / `0x01E2` | `1674 B` / `0x01E2` |
| `0x0C2` | `od_feature_flags[0..16]` | `[u8; 16]` | 16 OD8 flags | 16 OD8 flags | 16 OD8 flags |
| `0x0E2` / `0x162` | `od_gfx_max` / `od_gfx_min` | `u32` | OD GFX bounds (`MHz`) | OD GFX bounds (`MHz`) | OD GFX bounds (`MHz`) |
| `0x0EE` / `0x16E` | `od_mem_max` / `od_mem_min` | `u32` | OD Mem bounds (`MHz`) | OD Mem bounds (`MHz`) | OD Mem bounds (`MHz`) |
| `0x106` / `0x186` | `od_pwr_max` / `od_pwr_min` | `u32` | OD Power bounds (`%`) | OD Power bounds (`%`) | OD Power bounds (`%`) |
| `0x10A` / `0x18A` | `od_fan_max` / `od_fan_min` | `u32` | OD Fan RPM bounds | OD Fan RPM bounds | OD Fan RPM bounds |
| `0x10E` / `0x18E` | `od_acoustic_max` / `od_acoustic_min` | `u32` | OD Acoustic RPM bounds | OD Acoustic RPM bounds | OD Acoustic RPM bounds |
| `0x11A`..`0x122` | `od_mem_timing` / `pwr_mode` / `zero_rpm` | `[u32; 3]` | OD feature toggles | OD feature toggles | OD feature toggles |
| `0x1E2 + 0x004` | `features_to_run` | `u64` | `0x00000623B3DFAFFF` | `0x00000623A3DDAFFB` | `0x00000623A7FFEFFB` |
| `0x1E2 + 0x00C` | `socket_power_limit_ac` | `u16` | `195 W` (`0x00C3`) | `150 W` (`0x0096`) | `135 W` (`0x0087`) |
| `0x1E2 + 0x02C` | `tdc_limit_soc` | `u16` | `14 A` (`0x000E`) | `14 A` (`0x000E`) | `15 A` (`0x000F`) |
| `0x1E2 + 0x030` | `tdc_limit_gfx` | `u16` | `181 A` (`0x00B5`) | `141 A` (`0x008D`) | `130 A` (`0x0082`) |
| `0x1E2 + 0x034` | `temp_limit[0..8]` (`Edge` -> `Liquid1`) | `[u16; 9]` | `[100,110,105,115..]` | `[100,110,105,115..]` | `[110,105,105,115..]` |
| `0x1E2 + 0x050` | `throttler_policy` (`u32`, bits `1..19`) | `u32` | `0x000070FE` (10/19) | `0x000070FE` (10/19) | `0x000070FC` (9/19) |
| `0x1E2 + 0x064` | `ulv_voltage_vmin_gfx` / `soc` (`mV * 4`) | `[u16; 2]` | `725 mV` / `725 mV` | `775 mV` / `775 mV` | `681 mV` / `681 mV` |
| `0x1E2 + 0x068` | `min/max_voltage_gfx` / `soc` (`mV * 4`) | `[u16; 4]` | `750..1200 mV` | `800..1050 mV` | `700..1150 mV` |
| `0x1E2 + 0x080` | `curve_gfx` (`a, b, c`) | `[f32; 3]` | Static V/F GFX curve | Static V/F GFX curve | Static V/F GFX curve |
| `0x1E2 + 0x14C` | `freq_gfx_min` / `freq_gfx_max` | `[u16; 2]` | GFX min..max (`MHz`) | GFX min..max (`MHz`) | GFX min..max (`MHz`) |
| `0x1E2 + 0x16C` | `freq_soc_min` / `freq_soc_max` | `[u16; 2]` | SOC min..max (`MHz`) | SOC min..max (`MHz`) | SOC min..max (`MHz`) |
| `0x1E2 + 0x19C` | `freq_table_uclk[0..3]` | `[u16; 4]` | UCLK DPM `0..3` (`MHz`) | UCLK DPM `0..3` (`MHz`) | UCLK DPM `0..3` (`MHz`) |
| `0x1E2 + 0x1B4` | `freq_fclk_min` / `freq_fclk_max` | `[u16; 2]` | FCLK min..max (`MHz`) | FCLK min..max (`MHz`) | FCLK min..max (`MHz`) |
| `0x1E2 + 0x240` | `mem_vddci[0..3]` / `mem_mvdd[0..3]` | `[u16; 8]` | Per-DPM mem rails (`mV * 4`) | Per-DPM mem rails (`mV * 4`) | Per-DPM mem rails (`mV * 4`) |
| `0x1E2 + 0x27C` | `fan_stop_temp` / `fan_start_temp` | `[u16; 2]` | Stop / Start temp (`°C`) | Stop / Start temp (`°C`) | Stop / Start temp (`°C`) |
| `0x1E2 + 0x294` | `fan_pwm_min`..`fan_zero_rpm` | `16 B` | PWM, Acoustic, Throttle, Max, Target, ZeroRPM | PWM, Acoustic, Throttle, Max, Target, ZeroRPM | PWM, Acoustic, Throttle, Max, Target, ZeroRPM |
