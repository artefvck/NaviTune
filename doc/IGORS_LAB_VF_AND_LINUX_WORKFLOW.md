# NaviTune — Igor's LAB 3-Point V/F Curve & Cross-OS Workflow Guide

## 1. Igor's LAB 2-Stage V/F Solver (`Classic` Tab)

NaviTune implements the two-stage quadratic solver from **datspike / RTG (Igor's LAB `navi_curve_helper`)** natively in the **Classic** tab:

1. **Stage 1 — Silicon Residual `(d, e, f)`**:
   Solves the per-die AVFS residual from your **Stock V/F Points** `(x_i, y_stock_i)` in GHz & Volts against the VBIOS base VID curve `0x74E` `(a_stock, b_stock, c_stock)`:
   $$d \cdot x_i^2 + e \cdot x_i + f = y_{\text{stock},i} - (a_{\text{stock}} \cdot x_i^2 + b_{\text{stock}} \cdot x_i + c_{\text{stock}})$$

2. **Stage 2 — Modded `StaticVoltageOffset` (`0x7AA`) `(a_new, b_new, c_new)`**:
   Applies the **SMU11 Endpoint Correction** before solving `0x7AA`:
   - **Top (`Point 3 / Max`)**: `V_top_corr = V_top + 13 mV` (`+0.013 V`) to compensate for SMU11 high-frequency droop scaling.
   - **Bottom (`Point 1 / Min`)**: `V_bot_corr = V_bot - 9 mV` (`-0.009 V`) to keep the idle voltage floor stable.
   $$a_{\text{new}} \cdot x_i^2 + b_{\text{new}} \cdot x_i + c_{\text{new}} = y_{\text{mod,corr},i} - (d \cdot x_i^2 + e \cdot x_i + f)$$

### Recommended Daily RX 6600 (`Navi 23`) Reference Points

| Point | Frequency | Stock Voltage | Modded Target | Notes |
| :--- | :--- | :--- | :--- | :--- |
| **Point 1 (Bottom)** | `500 MHz` | `773 mV` | `773 mV` | Keeps idle & DPM transitions stable |
| **Point 2 (Mid)** | `1550 MHz` | `900 mV` | `885 mV` | Gentle curve (`|a| < 0.01`) avoids transient droop |
| **Point 3 (Top)** | `2350 MHz` | `1150 mV` | `1050 mV` | Reads ~`1.04 V` real `vddgfx` under 3D load |

> **Rule of Thumb**: Keep `|a|` small (`< 0.02`) so the curve transitions smoothly without steep dips in the mid-range. Always keep **Write to Voltage Offset (`0x7AA — Safe AVFS`)** and **SMU11 Endpoint Correction** enabled.

---

## 2. Voltage, `DcTol`, and `Calc` Tab Checks

- **`DcTol` (`0x7C2`)**: Stored in `0.25 mV` units (`225 raw = 56.25 mV`, matching MorePowerTool).
- **`Calc` Tab Verification Targets**:
  - **Effective Vmax**: `IN SAFE WINDOW` (`<= 1175 mV` on RDNA 2)
  - **DCBTC Droop vs GuardBand**: `BOOST SAFE`
  - **Board Power vs PPT0**: `HEADROOM OK` (e.g., `115 W` PPT0, `105 A` TDC GFX)

---

## 3. Cross-OS Deployment Cheat-Sheet

### Linux (`amdgpu` sysfs + `systemd`)
1. **Kernel Parameter (`/etc/default/grub`)**:
   Use `amdgpu.ppfeaturemask=0xfffd7fff` (never `0xffffffff`, which enables experimental `GFX_DCS` bits that cause `ring gfx timeout` resets on RDNA 2/3):
   ```bash
   sudo sed -i 's/^GRUB_CMDLINE_LINUX_DEFAULT=.*/GRUB_CMDLINE_LINUX_DEFAULT="quiet splash amdgpu.ppfeaturemask=0xfffd7fff"/' /etc/default/grub
   sudo update-grub
   ```
2. **RAM Test Before Installing**:
   - Select GPU from **Select GPU Path...** -> tune in **Classic** / **Power** / **Fan** -> **More -> 3. Advance -> Linux -> Write to GPU (sysfs)**.
   - Stress-test with `glmark2` and verify with `sensors amdgpu-pci-0300` and `cat /sys/class/drm/card1/device/pp_dpm_sclk`.
3. **Permanent Boot Persistence**:
   - Click **Install** in **More -> 3. Advance -> Linux**.
   - NaviTune snapshots the unmodified factory table to `/etc/navitune/stock_pp_table.bin`, writes diff-only keys to `/etc/navitune/ppt_override.cfg`, and enables `xppt-pptable.service` (`multi-user.target` + `graphical.target`) to patch `pp_table` after a desktop session (`UID >= 1000`) logs in.
   - Verify after reboot:
     ```bash
     journalctl -u xppt-pptable.service -b --no-pager
     cat /etc/navitune/ppt_override.cfg
     ```

### macOS (OpenCore)
- Open **More -> 3. Advance -> macOS**:
  - Apply **RX 6600 (Navi 23) 500 MHz Fix** (`VCN_PG = 0`, `300..2350 MHz`) if needed.
  - Export **`.plist`** (`PP,PhmSoftPowerPlayTable` under `DeviceProperties`), **Injector `.kext`**, or **ACPI `SSDT-sPPT.aml`**.

### Windows (Registry / MorePowerTool)
- Open **More -> 3. Advance -> Windows**:
  - Click **Write to Registry** -> **Restart GPU Driver** (or export **`.reg` / `.mpt`**).
