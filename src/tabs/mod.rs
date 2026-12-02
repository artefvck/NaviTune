pub mod classic;
pub mod calc;
pub mod advance_linux;
pub mod advance_macos;
pub mod advance;
pub mod advance_windows;
pub mod curve;
pub mod fan;
pub mod features;
pub mod frequency;
pub mod log_inspect;
pub mod log_capture;
pub mod dump_audit;
pub mod native_offset;
pub mod log_offset_audit;
pub mod log_struct_window;
pub mod log;
pub mod more_power_settings;
pub mod more;
pub mod more_throttler;
pub mod oc_limits;
pub mod power;
pub mod safe_tune;

impl crate::PowerPlayApp {
    pub fn is_card_usable(&self, card: crate::ppt_arch::PptCard) -> bool {
        let arch = crate::ppt_arch::PptArch::detect(&self.raw_buffer);
        arch.supports_card_in_buf(card, &self.raw_buffer)
    }
}
