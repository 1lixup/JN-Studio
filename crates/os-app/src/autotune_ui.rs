// Copyright (C) 2026 JN Studio
// SPDX-License-Identifier: GPL-3.0-or-later

//! Persistent-in-session controls for TRIA's Auto-Tune panel.
#[derive(Clone)]
pub struct UiState {
    pub pos: (f32, f32),
    /// Resizable panel dimensions in logical pixels.
    pub size: (f32, f32),
    pub placed: bool,
    /// Retune ms, Flex cents, Humanize %, Vibrato %, Throat %, Transpose semitones, Voice, Amount %.
    pub values: [i32; 8],
    /// Root note (C=0 ... B=11); scale choice (0 major, 1 minor, 2 harmonic minor, 3 chromatic).
    pub key: usize,
    pub scale: usize,
    pub notes: u16,
    pub classic: bool,
    /// Mixer track and FX slot currently edited by the floating Auto-Tune panel.
    pub slot: Option<(u16, u8)>,
}
impl Default for UiState {
    fn default() -> Self {
        Self { pos: (0.0, 0.0), size: (860.0, 520.0), placed: false, values: [20, 0, 0, 0, 100, 0, 1, 100], key: 0, scale: 0, notes: 0b1010_1011_0101, classic: false, slot: None }
    }
}
impl UiState {
    /// Sets one of the four rotary controls without coarse tap increments.
    pub fn set_rotary(&mut self, index: usize, value: i32) {
        let (lo, hi) = match index {
            0 => (0, 400),
            1 => (0, 200),
            2 => (0, 100),
            3 => (-100, 100),
            _ => return,
        };
        self.values[index] = value.clamp(lo, hi);
    }

    pub fn adjust(&mut self, index: usize) {
        match index {
            0 => self.values[0] = (self.values[0] + 10).rem_euclid(410),
            1 => self.values[1] = (self.values[1] + 10).rem_euclid(210),
            2 => self.values[2] = (self.values[2] + 10).rem_euclid(110),
            3 => self.values[3] = if self.values[3] >= 100 { -100 } else { self.values[3] + 10 },
            4 => self.values[4] = if self.values[4] >= 200 { 50 } else { (self.values[4] + 10).min(200) },
            5 => self.values[5] = if self.values[5] >= 24 { -24 } else { self.values[5] + 1 },
            7 => self.values[7] = (self.values[7] + 10).rem_euclid(110),
            6 => self.values[6] = (self.values[6] + 1) % 4,
            8 => self.key = (self.key + 1) % 12,
            9 => self.scale = (self.scale + 1) % 4,
            10 => self.classic = !self.classic,
            11..=22 => { self.notes ^= 1 << ((index - 11) % 12); self.scale = 3; }
            _ => {}
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotary_values_clamp_to_their_real_parameter_ranges() {
        let mut ui = UiState::default();
        ui.set_rotary(0, 137);
        ui.set_rotary(1, 83);
        ui.set_rotary(2, 47);
        ui.set_rotary(3, 100);
        assert_eq!(&ui.values[..4], &[137, 83, 47, 100]);
        ui.set_rotary(0, 900);
        ui.set_rotary(1, -20);
        ui.set_rotary(2, 500);
        ui.set_rotary(3, -100);
        assert_eq!(&ui.values[..4], &[400, 0, 100, -100]);
    }

    #[test]
    fn rotary_values_are_written_to_the_native_effect_state() {
        use os_dsp::plumbline as p;
        let mut ui = UiState::default();
        ui.set_rotary(0, 137);
        ui.set_rotary(1, 83);
        ui.set_rotary(2, 47);
        ui.set_rotary(3, 100);
        let bytes = slot_state(&ui);
        let value = |index: usize| {
            let at = index * 4;
            i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
        };
        assert_eq!(value(p::RETUNE), 137);
        assert_eq!(value(p::FLEX), 83);
        assert_eq!(value(p::HUMANIZE), 47);
        assert_eq!(value(p::VIBRATO), 200);
    }
}

/// Encodes the visible controls into Plumbline's persistent native-effect state.
pub fn slot_state(ui: &UiState) -> Vec<u8> {
    use os_dsp::plumbline as p;
    let mut v = p::defaults();
    v[p::KEY] = (ui.key + 1).min(12) as f32;
    v[p::SCALE] = match ui.scale {
        0 => p::key_scale::SCALE_MAJOR as f32,
        1 => p::key_scale::SCALE_MINOR as f32,
        2 => 3.0,
        _ => p::key_scale::SCALE_CUSTOM as f32,
    };
    v[p::NOTES] = f32::from(ui.notes);
    v[p::RETUNE] = ui.values[0] as f32;
    v[p::FLEX] = ui.values[1] as f32;
    v[p::HUMANIZE] = ui.values[2] as f32;
    // The new TRIA Tune UI is centered at 0%: map -100..+100 to Plumbline's 0..200 range.
    v[p::VIBRATO] = (ui.values[3] + 100).clamp(0, 200) as f32;
    v[p::THROAT] = ui.values[4] as f32;
    v[p::TRANSPOSE] = ui.values[5] as f32;
    v[p::VOICE] = ui.values[6] as f32;
    v[p::AMOUNT] = ui.values[7] as f32;
    v[p::MIX] = 100.0;
    v.iter().map(|x| (*x as i32).to_le_bytes()).flatten().collect()
}
