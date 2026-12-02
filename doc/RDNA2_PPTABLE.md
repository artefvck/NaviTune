# RDNA 2 PowerPlayTable Layout (`SMU 11.0`, `V4_9`, Navi 21 / 22 / 23 / 24)

Verified directly against `src/arch/rdna2.rs` (`AtomSmcDpmInfoV4_9`, `2,470 bytes` / `0x9A6`) and factory VBIOS images (`Navi21.rom` RX 6800/6900 XT, `Navi22.rom` RX 6700 XT, `Navi23.rom` RX 6600/6600 XT).

- **Struct**: `AtomSmcDpmInfoV4_9` (`2,470 bytes` for Navi 21/22/23; `2,690 bytes` for Navi 24)
- **Verified Compile-Time Assertions**: `35` fields checked via `offset_of!`

## Architecture Notes

- Full `2,470-byte` (`0x9A6`) `AtomSmcDpmInfoV4_9` layout with 64-bit `features_to_run` (`0x326`) and 16-byte `od_feature_flags[0..16]` (`0x0C2`).
- Supports all 18 `PptCard` panels including RDNA 2-exclusive `Thermal Vmin` (`0x3B2..0x3C2`), `Power Mode Acoustic` (`0x2F2..0x302`), and 4-preset `Power Modes` (`Quiet`, `Balanced`, `Turbo`, `Rage` @ `0x2DA..0x2F2`).
- Exposes full DFLL / Per-Part Droop (`0x382`, `0x5E6`, `0x5EA..0x626`), GuardBand (`0x736..0x7AA`), VC BTC (`0x80E..0x826`), 19-bit `ThrottlerPolicy` (`0x38E`), and 15-bit `DebugOverrides` (`0x826`) in the **More (MPT)** tab and CLI (`--dump-all` / `--audit`).

## Verified Binary Offset Map (`AtomSmcDpmInfoV4_9`)

| Offset | Struct Field | Rust Type | Notes & Scaling |
| :--- | :--- | :--- | :--- |
| `0x000` | `header` (`AtomCommonTableHeader`) | `5 B` | `size = 2470 B`, `format_rev = 0x0F..0x13` |
| `0x0C2` | `od_feature_flags[0..16]` | `[u8; 16]` | OverDrive 8 feature capability flags |
| `0x0E2` / `0x1E2` | `od_gfx_max` / `od_gfx_min` | `[u32; 2]` | OverDrive GFX clock range (`MHz`) |
| `0x0FA` / `0x1FA` | `od_mem_max` / `od_mem_min` | `[u32; 2]` | OverDrive Memory clock range (`MHz`) |
| `0x102` / `0x202` | `od_pwr_max` / `od_pwr_min` | `u32` | OverDrive Power slider ceiling/floor (`%`) |
| `0x106` / `0x206` | `od_fan_max` / `od_fan_min` | `u32` | OverDrive Fan RPM ceiling/floor (`RPM`) |
| `0x10A` / `0x20A` | `od_acoustic_max` / `od_acoustic_min` | `u32` | OverDrive Acoustic RPM ceiling/floor (`RPM`) |
| `0x116` / `0x11A` / `0x126` | `od_mem_timing` / `od_pwr_mode` / `od_zero_rpm` | `u32` | OverDrive UI feature toggles |
| `0x12A` / `0x22A` | `od_fan_curve_max` / `od_fan_curve_min` | `[OdFanPoint; 5]` | 5-point fan curve limits (`°C`, `PWM %`) |
| `0x2DA` | `pm_quiet..rage_limit` | `[u32; 4]` | `Quiet` / `Balanced` / `Turbo` / `Rage` power limits |
| `0x2EA` | `pm_quiet..rage_temp` | `[u16; 4]` | `Quiet` / `Balanced` / `Turbo` / `Rage` target temps (`°C`) |
| `0x2F2` | `ac_quiet..rage` | `[[u16; 2]; 4]` | Acoustic RPM & target temp per power mode |
| `0x322` | `smc_pptable_if_version` | `u32` | SMU 11.0 PPTable interface version |
| `0x326` | `features_to_run` | `u64` | 64-bit SMU feature enable bitmask (`VCN_PG` = Bit `22`) |
| `0x32E` | `socket_power_limit_ac[0..3]` | `[u16; 4]` | `PPT0`..`PPT3` socket power limits (`W`) |
| `0x336` | `socket_power_limit_ac_tau[0..3]` | `[u16; 4]` | PPT integration time constants (`ms`) |
| `0x33E` | `socket_power_limit_dc` | `u16` | DC battery power limit (`W`) |
| `0x346` | `power_limit_ac[0..3]` | `[u16; 4]` | Secondary AC power limits (`W`) |
| `0x34E` | `tdc_limit_gfx` / `tdc_limit_soc` | `[u16; 2]` | TDC current limits (`A`) |
| `0x352` | `tdc_limit_tau_gfx` / `tdc_limit_tau_soc` | `[u16; 2]` | TDC integration time constants (`ms`) |
| `0x356` | `temp_limit[0..9]` | `[u16; 9]` | `Edge`, `Hotspot`, `Mem`, `VR_GFX`, `VR_Mem0/1`, `VR_Soc`, `Liquid0/1` (`°C`) |
| `0x380` | `ulv_voltage_vmin_gfx` / `soc` / `vmax` | `[u16; 4]` | ULV voltage bounds (`mV * 4`) |
| `0x382` | `per_part_droop_vset_gfx[0..4]` | `[u16; 5]` | DFLL per-bin Vset thresholds (`mV * 4`: `[750, 850, 950, 1050, 1200] mV`) |
| `0x38E` | `throttler_policy` | `u32` | 19-bit throttler policy bitmask (bits `1..19`; `0x0000380C` = 5 active) |
| `0x3A6` | `min/max_voltage_gfx` / `soc` | `[u16; 4]` | Core GFX & Soc voltage range (`mV * 4`) |
| `0x3B2` | `tvmin_gfx`..`tvmin_hyst_soc` | `[u16; 8]` | Temperature-dependent Vmin (`°C` & `mV * 4`) |
| `0x52E` | `freq_gfx_min` / `freq_gfx_max` | `[u16; 2]` | GFX clock min/max (`MHz`) |
| `0x54E..0x5D6` | `freq_vclk`..`freq_fclk` | `[u16; 2]` each | `VCLK` (`0x54E`), `DCLK` (`0x55E`), `SOC` (`0x56E`), `DCEF` (`0x586`), `DISP` (`0x596`), `PIX` (`0x5A6`), `PHY` (`0x5B6`), `DTB` (`0x5C6`), `FCLK` (`0x5D6`) |
| `0x57E` | `freq_uclk[0..3]` | `[u16; 4]` | Memory UCLK DPM `0..3` frequencies (`MHz`) |
| `0x5E6` | `gfxclk_source` | `u8` | `0 = DFLL` (default RDNA 2), `1 = PLL` |
| `0x5EA` | `per_part_droop_model[0..4]` | `[QuadraticCoeff; 5]` | 5 bins of DFLL quadratic droop `(a, b, c)` (`GHz -> V`) |
| `0x65A` | `mem_clk_div[0..3]` | `[u8; 4]` | Memory clock dividers per DPM state |
| `0x66A` / `0x672` | `mem_vddci[0..3]` / `mem_mvdd[0..3]` | `[u16; 4]` | Memory controller & DRAM voltages (`mV * 4`) |
| `0x6F6` | `pcie_gen_speed` / `lanes` / `lclk` | `8 B` | PCIe Gen (`0x6F6`), Lanes (`0x6F8`), LCLK (`0x6FA`) |
| `0x6FE` / `0x700` | `fan_stop_temp` / `fan_start_temp` | `[u16; 2]` | Zero RPM stop & start temperature thresholds (`°C`) |
| `0x716..0x726` | `fan_pwm_min`..`fan_zero_rpm_enable` | `17 B` | Fan PWM min (`%`), Acoustic/Throttling/Max RPM, Target Temp/GFX, Mode, Hyst, ZeroRPM |
| `0x736` / `0x742` | `dbtc_gb_gfx_pll` / `dbtc_gb_gfx_dfll` | `QuadraticCoeff` | Quadratic BTC guardband `(a, b, c)` for GFX PLL & DFLL |
| `0x74E` / `0x766` | `static_volt_gfx` / `static_volt_soc` | `QuadraticCoeff` | Base static V/F curves `(a, b, c)` (**Curve** tab) |
| `0x75A` | `dbtc_gb_soc` | `QuadraticCoeff` | Quadratic BTC guardband `(a, b, c)` for Soc |
| `0x772` / `0x77A` | `aging_gb_override_gfx` / `soc` | `[f32; 2]` each | Linear `(m, b)` AgingGb overrides (`GHz -> V`) |
| `0x782` / `0x796` | `aging_gb_table_freq` / `volt` | `[f32; 5]` each | Factory 5-point frequency (`GHz`) & voltage (`V`) aging table |
| `0x7AA` / `0x7B6` | `static_volt_offset_gfx` / `soc` | `QuadraticCoeff` | AVFS Static Voltage Offset `(a, b, c)` (`GHz -> V`) |
| `0x7C2..0x7D6` | `dctol_gfx`..`dcbtc_gb_soc` | `20 B` | DC BTC tolerances, enable flags, min/max & guardband (`mV * 4`) |
| `0x80E` / `0x80F` | `btc_gb_gfx_dfll_model` / `vc_btc_enabled` | `[u8; 2]` | DFLL model (`0 = PerPart piece-wise linear`) & VC BTC enable (`1 = Enabled`) |
| `0x810..0x826` | `vc_btc_vmin_t0`..`vc_btc_vmin_b` | `22 B` | VC BTC thresholds (`mV * 4`, `0.25 mV` precision) & `PsmA/B`, `VminA/B` floats |
| `0x826` | `debug_overrides` | `u32` | 15-bit DPM debug overrides (bit `13` `DISABLE_VCN_PG` syncs with `smu_features[22]`) |
