// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! TRIA Auto-Tune pitch targeting primitives.
//! Note selection and correction control are separated from the audio shifter. Processing allocates no memory and takes no locks.

use crate::pitch;

/// Chromatic scale mask, bit 0 = C through bit 11 = B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale { pub root: u8, pub mask: u16 }

impl Scale {
    pub const CHROMATIC: Self = Self { root: 0, mask: 0x0fff };
    pub const MAJOR: u16 = 0b1010_1011_0101;
    pub const MINOR: u16 = 0b0101_1010_1101;
    pub const fn major(root: u8) -> Self { Self { root: root % 12, mask: Self::MAJOR } }
    pub const fn minor(root: u8) -> Self { Self { root: root % 12, mask: Self::MINOR } }
    pub const fn contains(self, note: i32) -> bool { self.mask & (1 << (note - self.root as i32).rem_euclid(12)) != 0 }
    /// Nearest allowed MIDI note. Ties resolve downwards.
    pub fn nearest(self, note: i32) -> i32 {
        for distance in 0..=6 {
            let down = note - distance;
            if self.contains(down) { return down; }
            if distance != 0 { let up = note + distance; if self.contains(up) { return up; } }
        }
        note
    }
}

/// User-facing correction settings. A zero retune time means instantaneous correction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params { pub scale: Scale, pub retune_ms: f32, pub amount: f32, pub humanize: f32 }
impl Default for Params {
    fn default() -> Self { Self { scale: Scale::CHROMATIC, retune_ms: 35.0, amount: 1.0, humanize: 0.0 } }
}

/// Per-voice controller. The returned pitch ratio is intended for the downstream audio shifter.
#[derive(Clone, Debug)]
pub struct Correction { params: Params, current_semitones: f32, target_semitones: f32, last_note: Option<i32> }
impl Correction {
    pub fn new(params: Params) -> Self { Self { params, current_semitones: 0.0, target_semitones: 0.0, last_note: None } }
    pub fn set_params(&mut self, params: Params) { self.params = params; }
    pub fn reset(&mut self) { self.current_semitones = 0.0; self.target_semitones = 0.0; self.last_note = None; }
    pub fn detected_note(&self) -> Option<i32> { self.last_note }
    /// Update from a detected fundamental in Hz. Invalid or quiet input returns None.
    pub fn update(&mut self, hz: f64, sample_rate: u32, block_frames: usize) -> Option<f32> {
        if !hz.is_finite() || !(40.0..=2000.0).contains(&hz) || sample_rate == 0 { return None; }
        let note = pitch::note_of(hz);
        let target = self.params.scale.nearest(note);
        self.last_note = Some(note);
        let semitone_delta = (f64::from(target) - (69.0 + 12.0 * (hz / 440.0).log2())) as f32;
        self.target_semitones = semitone_delta * self.params.amount.clamp(0.0, 1.0);
        let dead_zone = self.params.humanize.clamp(0.0, 1.0) * 0.45;
        if self.target_semitones.abs() < dead_zone { self.target_semitones = 0.0; }
        let seconds = block_frames as f32 / sample_rate as f32;
        let tau = self.params.retune_ms.max(0.0) / 1000.0;
        let smoothing = if tau <= 0.0001 { 1.0 } else { 1.0 - (-seconds / tau).exp() };
        self.current_semitones += (self.target_semitones - self.current_semitones) * smoothing;
        Some(2.0f32.powf(self.current_semitones / 12.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scale_finds_nearest_note_and_handles_octaves() {
        let c = Scale::major(0);
        assert_eq!(c.nearest(61), 60); assert_eq!(c.nearest(63), 62); assert_eq!(c.nearest(72), 72);
        assert!(Scale::minor(9).contains(69));
    }
    #[test] fn correction_moves_pitch_toward_scale_note() {
        let mut c = Correction::new(Params { scale: Scale::major(0), retune_ms: 0.0, amount: 1.0, humanize: 0.0 });
        let ratio = c.update(466.16, 48000, 256).unwrap();
        assert!(ratio < 1.0); assert_eq!(c.detected_note(), Some(70));
        assert!((ratio - 2.0f32.powf(-1.0 / 12.0)).abs() < 0.003);
    }
    #[test] fn invalid_pitch_does_not_change_state() {
        let mut c = Correction::new(Params::default());
        assert_eq!(c.update(f64::NAN, 48000, 256), None); assert_eq!(c.detected_note(), None);
    }
}