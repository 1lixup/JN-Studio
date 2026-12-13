// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later

//! Offline Plumbline vocal pitch correction used when a recorded take is finalized.
//! The untouched source is preserved before the corrected WAV replaces it.

use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::Arc;

use os_dsp::plumbline::{self, Plumbline, PlumblineTargets};
use os_engine::sample;

/// Settings exposed by the TRIA Auto-Tune panel. Values are clamped at the render boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub scale: os_dsp::autotune::Scale,
    /// 0 = instant; larger values soften correction.
    pub retune_ms: f32,
    /// 0 = no correction, 1 = full correction.
    pub amount: f32,
    /// 0 = no humanization, 1 = maximum humanization.
    pub humanize: f32,
    pub flex_cents: f32,
    pub vibrato: f32,
    pub throat: f32,
    pub transpose: f32,
    pub voice: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scale: os_dsp::autotune::Scale::CHROMATIC,
            retune_ms: 35.0,
            amount: 1.0,
            humanize: 0.0,
            flex_cents: 0.0,
            vibrato: 100.0,
            throat: 100.0,
            transpose: 0.0,
            voice: 1,
        }
    }
}

/// Backwards-compatible default used by automatic recording finalization.
pub fn correct_recording(path: &Path) -> Result<usize, String> {
    correct_recording_with(path, Settings::default())
}

/// Render a vocal take through Plumbline's YIN + TD-PSOLA engine.
/// Processing is block-based and keeps the original frame count and stereo channels.
pub fn correct_recording_with(path: &Path, settings: Settings) -> Result<usize, String> {
    let mut audio = sample::load(path).map_err(|e| e.to_string())?;
    let frames = audio.left.len().min(audio.right.len());
    if audio.rate == 0 || frames < 2048 {
        return Ok(0);
    }

    let mut values = plumbline::defaults();
    // Convert TRIA's root-relative scale mask to Plumbline's absolute pitch-class mask.
    let mut custom_mask = 0u16;
    for pc in 0..12 {
        if settings.scale.contains(pc) {
            custom_mask |= 1 << pc;
        }
    }
    if custom_mask == 0 {
        custom_mask = plumbline::key_scale::ALL_NOTES;
    }
    values[plumbline::KEY] = 0.0;
    values[plumbline::SCALE] = plumbline::key_scale::SCALE_CUSTOM as f32;
    values[plumbline::NOTES] = f32::from(custom_mask);
    values[plumbline::RETUNE] = settings.retune_ms.clamp(0.0, 400.0);
    values[plumbline::HUMANIZE] = settings.humanize.clamp(0.0, 1.0) * 100.0;
    values[plumbline::FLEX] = settings.flex_cents.clamp(0.0, 200.0);
    values[plumbline::VIBRATO] = settings.vibrato.clamp(0.0, 200.0);
    values[plumbline::THROAT] = settings.throat.clamp(50.0, 200.0);
    values[plumbline::TRANSPOSE] = settings.transpose.clamp(-24.0, 24.0);
    values[plumbline::VOICE] = settings.voice.clamp(0, 3) as f32;
    values[plumbline::AMOUNT] = settings.amount.clamp(0.0, 1.0) * 100.0;
    values[plumbline::MIX] = 100.0;
    values[plumbline::OUTPUT_GAIN] = 0.0;

    let mut engine = Plumbline::new(audio.rate, &values);
    engine.set_targets(Arc::new(PlumblineTargets::default()));

    const BLOCK: usize = 512;
    let latency = engine.latency_samples();
    // Flush the shifter's look-ahead and the final pitch-analysis window.
    let tail = latency.saturating_add((audio.rate as usize / 10).max(BLOCK));
    let total = frames.saturating_add(tail);
    let mut in_l = vec![0.0f32; BLOCK];
    let mut in_r = vec![0.0f32; BLOCK];
    let mut out_l = vec![0.0f32; BLOCK];
    let mut out_r = vec![0.0f32; BLOCK];
    let mut rendered_l = vec![0.0f32; frames];
    let mut rendered_r = vec![0.0f32; frames];
    let mut detected_voice = false;

    for block_start in (0..total).step_by(BLOCK) {
        for i in 0..BLOCK {
            let source = block_start + i;
            in_l[i] = if source < frames { audio.left[source] } else { 0.0 };
            in_r[i] = if source < frames { audio.right[source] } else { 0.0 };
        }
        engine.process((&in_l, &in_r), (&mut out_l, &mut out_r));
        if engine.reading()[2].is_finite() {
            detected_voice = true;
        }
        for i in 0..BLOCK {
            let output_at = block_start + i;
            if output_at >= latency {
                let dest = output_at - latency;
                if dest < frames {
                    rendered_l[dest] = out_l[i];
                    rendered_r[dest] = out_r[i];
                }
            }
        }
    }

    // Avoid replacing a take when the engine heard no voiced material.
    if !detected_voice || settings.amount <= 0.0 {
        return Ok(0);
    }

    audio.left[..frames].copy_from_slice(&rendered_l);
    audio.right[..frames].copy_from_slice(&rendered_r);

    let temp = path.with_extension("autotune.tmp.wav");
    let write_result = (|| -> Result<(), String> {
        let file = std::fs::File::create(&temp).map_err(|e| e.to_string())?;
        let mut out = BufWriter::new(file);
        os_engine::wav::write_f32_stereo_header(&mut out, audio.rate, frames as u64)
            .map_err(|e| e.to_string())?;
        for (l, r) in audio.left[..frames].iter().zip(&audio.right[..frames]) {
            out.write_all(&l.to_le_bytes())
                .and_then(|_| out.write_all(&r.to_le_bytes()))
                .map_err(|e| e.to_string())?;
        }
        out.flush().map_err(|e| e.to_string())?;

        let backup = path.with_extension("original.wav");
        if !backup.exists() {
            std::fs::copy(path, &backup)
                .map_err(|e| format!("could not preserve original take: {e}"))?;
        }
        std::fs::rename(&temp, path).map_err(|e| e.to_string())?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    write_result?;
    Ok(1)
}
