// Copyright (C) 2026 JN Studio
// SPDX-License-Identifier: GPL-3.0-or-later

//! TRIA's native vocal pitch-correction insert, backed by the Plumbline YIN + TD-PSOLA engine.

use super::Effect;
use os_dsp::plumbline::{self, Plumbline, PlumblineMeter};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

// UI-side meter registry keyed by the persistent mixer track and slot. Audio processing
// never touches this map; it only writes its own meter atomics.
static METERS: OnceLock<Mutex<HashMap<(u16, u8), Weak<PlumblineMeter>>>> = OnceLock::new();

pub fn meter_for(track: u16, slot: u8) -> Option<Arc<PlumblineMeter>> {
    METERS.get()?.lock().ok()?.get(&(track, slot))?.upgrade()
}

/// The saved state is one little-endian i32 per Plumbline parameter.
pub const STATE_LEN: usize = plumbline::COUNT * 4;

pub struct AutoTune {
    engine: Plumbline,
}

impl AutoTune {
    pub fn new(sample_rate: u32) -> Self {
        Self::with_values(sample_rate, &plumbline::defaults())
    }

    pub fn with_values(sample_rate: u32, values: &[f32]) -> Self {
        Self { engine: Plumbline::new(sample_rate, values) }
    }

    pub fn with_values_for_slot(sample_rate: u32, values: &[f32], track: u16, slot: u8) -> Self {
        let engine = Plumbline::new(sample_rate, values);
        let registry = METERS.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(mut meters) = registry.lock() {
            meters.retain(|_, meter| meter.strong_count() > 0);
            meters.insert((track, slot), Arc::downgrade(engine.meter()));
        }
        Self { engine }
    }

    pub fn from_state(state: &[u8], sample_rate: u32) -> Option<Self> {
        let values = Self::values_from_state(state)?;
        Some(Self::with_values(sample_rate, &values))
    }

    pub fn from_state_for_slot(state: &[u8], sample_rate: u32, track: u16, slot: u8) -> Option<Self> {
        let values = Self::values_from_state(state)?;
        Some(Self::with_values_for_slot(sample_rate, &values, track, slot))
    }

    fn values_from_state(state: &[u8]) -> Option<Vec<f32>> {
        if !state.is_empty() && state.len() < STATE_LEN {
            return None;
        }
        let defaults = plumbline::defaults();
        Some(if state.is_empty() {
            defaults.to_vec()
        } else {
            (0..plumbline::COUNT)
                .map(|k| i32::from_le_bytes(state[k * 4..k * 4 + 4].try_into().unwrap()) as f32)
                .collect()
        })
    }

    pub fn to_state(&self) -> Vec<u8> {
        (0..plumbline::COUNT)
            .map(|k| (self.engine.param(k) as i32).to_le_bytes())
            .flatten()
            .collect()
    }

    pub fn set_param(&mut self, index: usize, value: f32) {
        self.engine.set_param(index, value);
    }
}

impl Effect for AutoTune {
    fn process(&mut self, buf: &mut [f32]) {
        for frame in buf.chunks_exact_mut(2) {
            let (l, r) = self.engine.process_frame(frame[0], frame[1]);
            frame[0] = l;
            frame[1] = r;
        }
    }

    fn latency(&self) -> usize {
        self.engine.latency_samples()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_uses_defaults_and_round_trips() {
        let fx = AutoTune::from_state(&[], 48_000).unwrap();
        let state = fx.to_state();
        assert_eq!(state.len(), STATE_LEN);
        assert!(AutoTune::from_state(&state, 48_000).is_some());
        assert!(AutoTune::from_state(&[0; 4], 48_000).is_none());
    }

    #[test]
    fn reports_plumbline_latency_and_processes_stereo() {
        let mut fx = AutoTune::new(48_000);
        assert_eq!(fx.latency(), plumbline::latency_for(48_000));
        let mut audio = vec![0.0; 512];
        fx.process(&mut audio);
        assert!(audio.iter().all(|x| x.is_finite()));
    }
}
