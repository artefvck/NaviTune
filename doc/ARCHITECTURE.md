# NaviTune Architecture Overview

NaviTune (`navitune`) is a cross-platform Rust + `egui`/`eframe` GPU PowerPlayTable (`PPTable`) and VBIOS ROM inspector/editor supporting **6 AMD Radeon silicon generations**:

1. **Polaris** (`SMU 8.0`, `rev 0x07`, e.g., RX 470/480/570/580/590)
2. **Vega 10** (`SMU 9.0`, `rev 0x08`, e.g., RX Vega 56/64)
3. **Vega 20** (`SMU 11.0`, `rev 0x0B`, e.g., Radeon VII / Radeon Pro VII, `1534 B` & `1924 B`)
4. **RDNA 1** (`SMU 11.0`, `rev 0x0C` / `V4_5`, e.g., RX 5500/5600/5700 XT)
5. **RDNA 2** (`SMU 11.0`, `rev 0x0F..0x13` / `V4_9`, `2470 B` & `2690 B`, e.g., RX 6400/6500/6600/6700/6800/6900 XT)
6. **RDNA 3** (`SMU 13.0`, `rev 0x14..=0x16` / `V4_12`, `5424 B`, e.g., RX 7600/7700/7800/7900 XTX)

## Core Modules
- **`src/arch/detect.rs`**: Central silicon classifier (`PptArch`) and 18-card capability matrix (`PptCard`), controlling card visibility, OverDrive/Safe Tune ceilings (`od_power_bounds`, `safe_thermal_ceilings`, `safe_tune_risk_ceilings`), and bitmask decoding (`PHM_PlatformCaps` vs `FeaturesToRun`).
- **`src/arch/polaris.rs` / `vega.rs` / `rdna1.rs` / `rdna2.rs` / `rdna3.rs`**: Zero-copy / padded-slice binary parsers and writers for each generation.
- **`src/io/vbios.rs`**: VBIOS ROM scanner (`0x55AA` PCI expansion ROM header + AtomBIOS Master Data Table `PowerPlayInfo` locator) supporting direct ROM open & surgical in-place VBIOS save.
- **`src/ui/cards.rs`**: Adaptive UI layout (`two_col_cards_adaptive`, `draw_card`, `draw_arch_note_card`) that hides non-usable cards per architecture, collapses single-column tabs to 100% width, and renders framed architectural summary cards when a tab has no applicable sub-tables.
- **`src/tabs/`**:
  - `features.rs`: OverDrive & Platform Capabilities checklist with factory baseline tracking (`●` dirty indicator) + 64-bit `PPTable Features` viewport (`Vega 20` & `RDNA 1–3`).
  - `oc_limits.rs`, `power.rs`, `frequency.rs`, `curve.rs`, `fan.rs`: Architecture-gated tuning editors with factory baseline tracking (`draw_tracked_drag`).
  - `safe_tune.rs`: Architecture-aware electrical, clock, thermal, and SMU safety guard validator.
  - `log_dump_audit_tab.rs`, `log_native_offset_tab.rs`, `log_offset_audit_tab.rs`, `log_struct_window_tab.rs`: Live hex dump, VBIOS offset map, and decoded variable auditor.

## Modular Source Layout (`src/`)

```text
src/
├── main.rs                    # Desktop GUI entrypoint, macOS Settings sidebar/search & PowerPlayApp shell
├── cli/                       # Headless CLI (--inspect, --dump-all, --export-oc, --export-reg, --export-bin, --preset, --diff, --audit)
├── arch/                      # Silicon binary layouts & capability matrix (Polaris -> RDNA 3)
│   ├── detect.rs              # PptArch detection, tab/card capability matrix
│   ├── polaris.rs             # Polaris SMU 8.0 (rev 0x07)
│   ├── rdna1.rs               # RDNA 1 V4_5 (Navi 10/12/14)
│   ├── rdna2.rs               # RDNA 2 V4_9 (Navi 21/22/23/24)
│   ├── rdna3.rs               # RDNA 3 V4_12 (Navi 31/32/33)
│   ├── smu_features.rs        # SMU feature bitmask definitions
│   └── vega.rs                # Vega 10 (rev 0x08) & Vega 20 (rev 0x0B) + VegaParsedState
├── io/                        # Binary load/sync, VBIOS ROM & export formats
│   ├── export.rs              # macOS OpenCore .plist, Windows .reg, Linux sysfs
│   ├── import.rs              # .bin, .ppt, .rom, .plist, .reg importers
│   ├── ppt.rs                 # PPTable load & bidirectional field sync
│   └── vbios.rs               # AtomBIOS / 1-byte aligned $PSP VBIOS extraction & 0x21 checksum patching
├── platform/                  # OS detection & live GPU telemetry
│   ├── advance_os.rs          # Host OS target helpers
│   ├── gpu_telemetry.rs       # Live clocks, temp, power & fan telemetry
│   └── macos_ioreg.rs         # macOS IORegistry GPU discovery
├── tabs/                      # Modular UI tabs (alphabetical)
│   ├── advance.rs             # Multi-OS export & injection tab
│   ├── curve.rs               # V/F curve coefficients + interactive drag-plot
│   ├── dump_audit.rs          # Full system & decoded variable dump
│   ├── fan.rs                 # Fan settings, Zero RPM + interactive drag-plot
│   ├── features.rs            # OverDrive & SMU feature checklists
│   ├── frequency.rs           # GFX, SoC, FCLK & Memory DPM clocks
│   ├── log.rs                 # Capture log, offset audit & struct inspector
│   ├── more.rs                # More (MPT) sub-tabs, Curve Settings & Debug Overrides modals
│   ├── more_power_settings.rs # More Power Limits (PPT0..3, TDC & Tau) modal
│   ├── more_throttler.rs      # ThrottlerPolicy (19-bit) & Debug DPM Overrides modals
│   ├── native_offset.rs       # Live PPTable & VBIOS hex offset map
│   ├── oc_limits.rs           # OverDrive ceilings
│   ├── power.rs               # Power limit, TDC & voltage rails
│   └── safe_tune.rs           # Architecture-calibrated safety guidelines & presets
└── ui/                        # Reusable cards, plots, presets, modals & theme
    ├── cards.rs               # Adaptive card grid, field boxes & tracked checklists
    ├── curve_plot.rs          # Interactive Fan & V/F curve 2D drag-plots
    ├── more_popups.rs         # Pop-out power & throttler dialogs
    ├── safe_presets.rs        # Quiet Undervolt, Balanced OC & Auto-Fix Risks
    ├── save_diff_modal.rs     # Pre-Save Binary Diff, VBIOS Checksum Audit & ROM verification modal
    └── theme.rs               # Modern theme, zero-value read-only guards & AtomBIOS ROM verifier
```

## Zero-Byte Unmodified Round-Trip Parity
- All 6 GPU generations preserve sub-millivolt (`qmv = mV * 4`) remainders, upper reserved/flag bits, and compact sub-table boundaries so saving an untouched table yields **0 modified bytes** (`tests/offset_audit_parity.rs`).
