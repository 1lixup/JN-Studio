// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! JN Studio logo, generated from `assets/logo/logo-colored-mango.svg` and `logo-greyscale-mango.svg` by
//! `tools/logo/gen.py`: do not edit. Absolute M/L/Q/C/Z path data in viewBox units.

pub const VIEW_W: f32 = 512.0;
pub const VIEW_H: f32 = 512.0;

// The full-colour logo's parts, back to front: label and shimmer, badge, musical note, JN mark and equalizer bars.
// The greyscale mark is the same shapes without the badge, label and shimmer.
pub const LABEL: &str = "M 174 82 L 174 96 L 190 96 L 190 82 Z M 206 82 L 206 96 L 222 96 L 222 82 Z M 238 82 L 238 96 L 254 96 L 254 82 Z M 270 82 L 270 96 L 286 96 L 286 82 Z M 302 82 L 302 96 L 318 96 L 318 82 Z";
pub const SHIMMER: &str = "M 380 118 C 380 106 390 96 402 96 C 414 96 424 106 424 118 L 424 142 C 424 154 414 164 402 164 C 390 164 380 154 380 142 Z";
pub const RECORD: &str = "M 256 36 C 134.5 36 36 134.5 36 256 C 36 377.5 134.5 476 256 476 C 377.5 476 476 377.5 476 256 C 476 134.5 377.5 36 256 36 Z";
pub const CENTER: &str = "M 256 118 C 242 118 230 130 230 144 L 230 250 C 230 264 242 276 256 276 C 270 276 282 264 282 250 L 282 168 L 326 168 L 326 250 C 326 289 295 320 256 320 C 217 320 186 289 186 250 L 186 144 C 186 130 198 118 212 118 Z";
pub const RIND: &str = "M 112 352 L 112 220 C 112 206 124 194 138 194 C 152 194 164 206 164 220 L 164 352 L 210 352 L 210 220 C 210 206 222 194 236 194 C 250 194 262 206 262 220 L 262 352 L 308 352 L 308 220 C 308 206 320 194 334 194 C 348 194 360 206 360 220 L 360 352 L 400 352 L 400 220 C 400 206 412 194 426 194 C 440 194 452 206 452 220 L 452 352 C 452 380 430 402 402 402 L 138 402 C 124 402 112 390 112 376 Z";
pub const SLICES: [&str; 4] = [
    "M 112 430 L 164 430 L 164 456 L 112 456 Z",
    "M 190 430 L 242 430 L 242 456 L 190 456 Z",
    "M 268 430 L 320 430 L 320 456 L 268 456 Z",
    "M 346 430 L 398 430 L 398 456 L 346 456 Z",
];

/// The greyscale mark, drawn in one tint (`icons::logo`).
pub const PATHS: &[&str] = &[CENTER, RIND, SLICES[0], SLICES[1], SLICES[2], SLICES[3]];
