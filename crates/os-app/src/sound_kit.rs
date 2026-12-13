// Copyright (C) 2026 Artig3nce
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The TRIA Starter Kit as files: the twenty-four drum and bass sounds of `os_engine::kit`, written once as WAVs into `Sounds/TRIA Starter Kit` of
//! the user folder (the folder the Android build keeps its starter kit in too) and shown in the Browser as the folder
//! "TRIA Starter Kit". Made from maths alone, so they are free to ship with the app (GPL 3.0 or later). Made once: a kit the
//! user deleted, or took out of the Browser, stays gone.

use std::path::{Path, PathBuf};

use crate::prefs;

/// Where the kit is, under the user folder.
const FOLDER: [&str; 2] = ["Sounds", "TRIA Starter Kit"];
/// The name the Browser shows the folder under.
pub const BROWSER_NAME: &str = "TRIA Starter Kit";
/// Set once the kit was made.
const KEY: &str = "tria_starter_kit_made";
/// The rate the kit is made at.
const RATE: u32 = 44100;

/// Makes the kit in `root` once, and returns its folder when it was made now. Not again once made (nor over a folder
/// that is there).
pub fn ensure(root: &Path) -> Result<Option<PathBuf>, String> {
    let dir = FOLDER.iter().fold(root.to_path_buf(), |p, part| p.join(part));
    // Move the previous visible Mango Kit into the TRIA folder, retaining user-edited samples.
    let legacy = root.join("Sounds").join("Mango Kit");
    if legacy.is_dir() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut complete = true;
        for entry in std::fs::read_dir(&legacy).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if !entry.file_type().map_err(|e| e.to_string())?.is_file() {
                complete = false;
                continue;
            }
            let original = entry.file_name().to_string_lossy().into_owned();
            let clean = original.strip_prefix("Mango ").unwrap_or(&original);
            let target = dir.join(clean);
            if !target.exists() && std::fs::copy(entry.path(), &target).is_err() {
                complete = false;
            }
        }
        if complete {
            std::fs::remove_dir_all(&legacy).map_err(|e| e.to_string())?;
        }
    }
    if prefs::text(KEY).is_some() {
        return Ok(None);
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut created = false;
    for (name, make) in os_engine::kit::SOUNDS {
        // Keep bass instruments in their own Browser category instead of mixing them with drum one-shots.
        let category = if name.starts_with("808 ") || name.starts_with("Bass ") {
            dir.join("808 & Bass")
        } else {
            dir.clone()
        };
        std::fs::create_dir_all(&category).map_err(|e| e.to_string())?;
        let target = category.join(format!("{name}.wav"));
        if target.is_file() {
            continue;
        }
        let s = make(RATE);
        let frames: Vec<f32> = s.left.iter().zip(&s.right).flat_map(|(l, r)| [*l, *r]).collect();
        let mut bytes = Vec::new();
        os_engine::wav::write_f32_stereo(&mut bytes, s.rate, &frames).map_err(|e| e.to_string())?;
        std::fs::write(target, bytes).map_err(|e| e.to_string())?;
        created = true;
    }
    prefs::set_text(KEY, "1");
    Ok(if created { Some(dir) } else { None })
}

/// Starts with the kit in the Browser: made now (`ensure`), its folder is added to the Browser's folders under its
/// name and the list is kept. The list's order is the user's: the kit goes last.
pub fn offer(s: &mut crate::app::State, root: &Path) -> Result<(), String> {
    // Migrate first: ensure() may remove the legacy directory. Only then can we safely
    // remove its stale Browser entry, regardless of whether migration just happened.
    let made = ensure(root)?;
    let legacy = root.join("Sounds").join("Mango Kit");
    if !legacy.exists() {
        s.browser_folders.retain(|p| p != &legacy);
        s.browser_names.remove(&legacy);
    }
    if let Some(dir) = made {
        if !s.browser_folders.contains(&dir) {
            s.browser_folders.push(dir.clone());
        }
        s.browser_names.insert(dir, BROWSER_NAME.into());
        crate::browser::save_folders(s);
    } else {
        let dir = FOLDER.iter().fold(root.to_path_buf(), |p, part| p.join(part));
        if dir.exists() && !s.browser_folders.contains(&dir) {
            s.browser_folders.push(dir.clone());
            s.browser_names.insert(dir, BROWSER_NAME.into());
            crate::browser::save_folders(s);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("os_sound_kit_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// The kit is made once: twenty-four WAVs that read back as audio, in `Sounds/TRIA Starter Kit`, listed in the Browser as
    /// "TRIA Starter Kit" (once); a second call does nothing, and a folder the user deleted is not made again.
    #[test]
    fn the_kit_is_made_once_and_the_browser_lists_it() {
        let root = temp("once");
        let kept = prefs::text(KEY);
        prefs::set_text(KEY, "");
        let mut app = crate::app::App::new(None);
        offer(&mut app.state, &root).unwrap();
        let dir = root.join("Sounds").join("TRIA Starter Kit");
        let names: Vec<String> = std::fs::read_dir(&dir).unwrap()
            .filter_map(|e| e.ok()).filter(|e| e.file_type().unwrap().is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names.len(), 18, "drum one-shots stay in the kit root");
        assert!(names.contains(&"Kick Deep.wav".to_string()) && names.contains(&"Crash.wav".to_string()));
        let bass_dir = dir.join("808 & Bass");
        let mut bass: Vec<String> = std::fs::read_dir(&bass_dir).unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        bass.sort();
        assert_eq!(bass.len(), 6, "three 808s and three bass sounds");
        assert!(bass.contains(&"808 Sub.wav".to_string()) && bass.contains(&"808 Punch.wav".to_string())
            && bass.contains(&"808 Glide.wav".to_string()) && bass.contains(&"Bass Sub.wav".to_string())
            && bass.contains(&"Bass Pluck.wav".to_string()) && bass.contains(&"Bass Growl.wav".to_string()));
        for n in names.iter().chain(bass.iter()) {
            let sample_path = if bass.contains(n) { bass_dir.join(n) } else { dir.join(n) };
            let s = os_engine::sample::load(&sample_path).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(s.left.len() > 4000 && s.left.iter().any(|v| v.abs() > 0.5), "{n} holds audio");
        }
        assert!(app.state.browser_folders.contains(&dir));
        assert_eq!(app.state.browser_names.get(&dir).map(String::as_str), Some(BROWSER_NAME));
        let listed = app.state.browser_folders.len();
        offer(&mut app.state, &root).unwrap();
        assert_eq!(app.state.browser_folders.len(), listed, "listed once");
        assert_eq!(ensure(&root).unwrap(), None, "not made twice");
        // Made: deleting it does not bring it back.
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(ensure(&root).unwrap(), None);
        assert!(!dir.exists());
        prefs::set_text(KEY, kept.as_deref().unwrap_or(""));
        let _ = std::fs::remove_dir_all(&root);
    }
}
