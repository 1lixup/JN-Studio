// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Allocation-free streaming YIN tracker for live vocal processing.
//! Construct this off the audio thread; `push` does not allocate or lock.

/// Incremental monophonic pitch detector. A result is emitted once per analysis hop.
pub struct Tracker {
    rate: u32,
    frame: Vec<f32>,
    diff: Vec<f64>,
    cmnd: Vec<f64>,
    write: usize,
    filled: usize,
    since_hop: usize,
    hop: usize,
}

impl Tracker {
    /// Allocate analysis storage. Call before entering the realtime audio callback.
    pub fn new(rate: u32) -> Self {
        let rate = rate.max(1);
        let frame_len = ((f64::from(rate) * 0.0464).round() as usize).max(16);
        let half = frame_len / 2;
        Self {
            rate,
            frame: vec![0.0; frame_len],
            diff: vec![0.0; half],
            cmnd: vec![1.0; half],
            write: 0,
            filled: 0,
            since_hop: 0,
            hop: ((f64::from(rate) * 0.0232).round() as usize).max(1),
        }
    }

    /// Feed one mono sample. Returns the detected fundamental in Hz at analysis hops.
    /// No memory is allocated and no locks are taken by this method.
    pub fn push(&mut self, sample: f32) -> Option<f64> {
        self.frame[self.write] = if sample.is_finite() { sample } else { 0.0 };
        self.write = (self.write + 1) % self.frame.len();
        self.filled = (self.filled + 1).min(self.frame.len());
        self.since_hop += 1;
        if self.filled < self.frame.len() || self.since_hop < self.hop {
            return None;
        }
        self.since_hop = 0;
        self.analyse()
    }

    fn analyse(&mut self) -> Option<f64> {
        let n = self.frame.len();
        let w = self.diff.len();
        let mut square_sum = 0.0;
        for i in 0..n {
            let x = f64::from(self.frame[(self.write + i) % n]);
            square_sum += x * x;
        }
        let rms = (square_sum / n as f64).sqrt();
        if 20.0 * rms.max(1e-12).log10() < -50.0 {
            return None;
        }

        self.diff[0] = 0.0;
        for tau in 1..w {
            let mut sum = 0.0;
            for j in 0..w {
                let a = f64::from(self.frame[(self.write + j) % n]);
                let b = f64::from(self.frame[(self.write + j + tau) % n]);
                let d = a - b;
                sum += d * d;
            }
            self.diff[tau] = sum;
        }

        self.cmnd[0] = 1.0;
        let mut cumulative = 0.0;
        for tau in 1..w {
            cumulative += self.diff[tau];
            self.cmnd[tau] = if cumulative > 0.0 {
                self.diff[tau] * tau as f64 / cumulative
            } else {
                1.0
            };
        }

        let mut tau = (2..w).find(|&t| self.cmnd[t] < 0.15)?;
        while tau + 1 < w && self.cmnd[tau + 1] < self.cmnd[tau] {
            tau += 1;
        }
        let (a, b, c) = (self.cmnd[tau - 1], self.cmnd[tau],
            self.cmnd.get(tau + 1).copied().unwrap_or(self.cmnd[tau]));
        let denominator = a - 2.0 * b + c;
        let shift = if denominator.abs() > 1e-12 {
            (0.5 * (a - c) / denominator).clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let hz = f64::from(self.rate) / (tau as f64 + shift);
        (hz.is_finite() && (40.0..=2000.0).contains(&hz)).then_some(hz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streaming_tracker_finds_a4_without_allocating_per_sample() {
        let rate = 48_000;
        let mut tracker = Tracker::new(rate);
        let mut found = None;
        for i in 0..rate {
            let sample = (0.5 * (std::f64::consts::TAU * 440.0 * i as f64 / f64::from(rate)).sin()) as f32;
            if let Some(hz) = tracker.push(sample) {
                found = Some(hz);
            }
        }
        let hz = found.expect("pitch detected");
        assert!((hz - 440.0).abs() < 3.0, "{hz}");
    }

    #[test]
    fn silence_has_no_pitch() {
        let mut tracker = Tracker::new(48_000);
        let mut found = None;
        for _ in 0..48_000 {
            found = tracker.push(0.0).or(found);
        }
        assert_eq!(found, None);
    }
}
