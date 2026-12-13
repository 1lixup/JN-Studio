// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later

//! Offline vocal pitch correction used when a recorded take is closed.
//! The source is replaced only after a complete temporary WAV has been written.

use std::io::{BufWriter, Write};
use std::path::Path;

use os_dsp::{autotune::Scale, pitch, stretch};
use os_engine::sample;

pub fn correct_recording(path: &Path) -> Result<usize, String> {
    let mut audio = sample::load(path).map_err(|e| e.to_string())?;
    if audio.rate == 0 || audio.left.len() < 2048 {
        return Ok(0);
    }
    let regions = pitch::regions(&audio.left, &audio.right, audio.rate);
    let scale = Scale::CHROMATIC;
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
        if semitones.abs() < 0.04 {
            continue;
        }
        let ratio = 2.0f64.powf(semitones / 12.0);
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
