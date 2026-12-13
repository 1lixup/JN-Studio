// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later

//! Offline vocal pitch correction used when a recorded take is closed.
//! The source is replaced only after a complete temporary WAV has been written.

use std::io::{BufWriter, Write};
use std::path::Path;

use os_dsp::{autotune::Scale, pitch, stretch};
use os_engine::sample;

/// Settings exposed by the TRIA Auto-Tune panel. Values are clamped at the render boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub scale: Scale,
    /// 0 = instant; larger values soften correction over the detected note region.
    pub retune_ms: f32,
    /// 0 = no correction, 1 = full correction.
    pub amount: f32,
    /// 0 = correct every detected deviation; larger values preserve more natural pitch drift.
    pub humanize: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { scale: Scale::CHROMATIC, retune_ms: 35.0, amount: 1.0, humanize: 0.0 }
    }
}

/// Backwards-compatible default used by automatic recording finalization.
pub fn correct_recording(path: &Path) -> Result<usize, String> {
    correct_recording_with(path, Settings::default())
}

/// Render a vocal take with the selected key/scale and correction controls.
pub fn correct_recording_with(path: &Path, settings: Settings) -> Result<usize, String> {
    let mut audio = sample::load(path).map_err(|e| e.to_string())?;
    if audio.rate == 0 || audio.left.len() < 2048 {
        return Ok(0);
    }
    let regions = pitch::regions(&audio.left, &audio.right, audio.rate);
    let scale = settings.scale;
    let amount = settings.amount.clamp(0.0, 1.0);
    let humanize = settings.humanize.clamp(0.0, 1.0);
    let mut corrected = 0usize;
    let fade = ((f64::from(audio.rate) * 0.012).round() as usize).max(1);

    for (start, len, note) in regions {
        let end = start.saturating_add(len).min(audio.left.len());
        if end <= start || len < 1024 {
            continue;
        }
        let actual = {
            let mono: Vec<f32> = audio.left[start..end].iter().zip(&audio.right[start..end])
                .map(|(l, r)| 0.5 * (l + r)).collect();
            match pitch::yin(&mono, audio.rate) {
                Some(hz) if (40.0..=2000.0).contains(&hz) => hz,
                _ => continue,
            }
        };
        let target = scale.nearest(note);
        let target_hz = 440.0 * 2.0f64.powf((f64::from(target) - 69.0) / 12.0);
        let semitones = 12.0 * (target_hz / actual).log2();
        // Humanize establishes a dead-zone in cents, while Amount scales the correction itself.
        let dead_zone = humanize * 45.0;
        if semitones.abs() * 100.0 < dead_zone + 4.0 || amount <= 0.0 {
            continue;
        }
        // Retune Speed controls how quickly the correction is reached within this note region.
        // A zero value is instantaneous; longer settings retain more of the original pitch movement.
        let duration_ms = (end - start) as f32 * 1000.0 / audio.rate as f32;
        let speed = if settings.retune_ms <= 0.0 { 1.0 } else {
            1.0 - (-duration_ms / settings.retune_ms.clamp(1.0, 1000.0)).exp()
        };
        let applied_semitones = semitones * f64::from(amount * speed);
        let ratio = 2.0f64.powf(applied_semitones / 12.0);
        let (shift_l, shift_r) = stretch::whole(
            &audio.left[start..end], &audio.right[start..end], audio.rate, end - start, ratio,
        );
        let blend = fade.min((end - start) / 2);
        for i in 0..(end - start) {
            let edge = i.min(end - start - 1 - i);
            let mix = if edge < blend { edge as f32 / blend as f32 } else { 1.0 };
            audio.left[start + i] = audio.left[start + i] * (1.0 - mix) + shift_l[i] * mix;
            audio.right[start + i] = audio.right[start + i] * (1.0 - mix) + shift_r[i] * mix;
        }
        corrected += 1;
    }

    if corrected == 0 {
        return Ok(0);
    }
    let temp = path.with_extension("autotune.tmp.wav");
    let write_result = (|| -> Result<(), String> {
        let file = std::fs::File::create(&temp).map_err(|e| e.to_string())?;
        let mut out = BufWriter::new(file);
        os_engine::wav::write_f32_stereo_header(&mut out, audio.rate, audio.frames() as u64)
            .map_err(|e| e.to_string())?;
        for (l, r) in audio.left.iter().zip(&audio.right) {
            out.write_all(&l.to_le_bytes()).and_then(|_| out.write_all(&r.to_le_bytes()))
                .map_err(|e| e.to_string())?;
        }
        out.flush().map_err(|e| e.to_string())?;

        // Keep the untouched take before replacing it with the corrected render.
        // Never overwrite an existing backup: it is the user's original recording.
        let backup = path.with_extension("original.wav");
        if !backup.exists() {
            std::fs::copy(path, &backup).map_err(|e| format!("could not preserve original take: {e}"))?;
        }
        std::fs::rename(&temp, path).map_err(|e| e.to_string())?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    write_result?;
    Ok(corrected)
}
