// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! JN Studio logo, generated from assets/logo/logo-colored-mango.svg and
//! logo-greyscale-mango.svg by tools/logo/gen.py: do not edit. Absolute path data in viewBox units.

pub const VIEW_W: f32 = 512.0;
pub const VIEW_H: f32 = 512.0;

pub const LABEL: &str = "";
pub const SHIMMER: &str = "";
pub const RECORD: &str = "M 256 36 C 134.5 36 36 134.5 36 256 C 36 377.5 134.5 476 256 476 C 377.5 476 476 377.5 476 256 C 476 134.5 377.5 36 256 36 Z";
pub const CENTER: &str = "M 118 142 L 230 142 L 230 187 L 168 187 L 168 313 C 168 343 144 367 114 367 L 94 367 L 94 322 L 114 322 C 119 322 123 318 123 313 Z";
pub const RIND: &str = "M 252 367 L 252 142 L 307 142 L 399 279 L 399 142 L 454 142 L 454 367 L 401 367 L 307 228 L 307 367 Z";
pub const SLICES: [&str; 4] = [
    "M 70 410 L 92 410 L 92 442 L 70 442 Z",
    "M 106 392 L 128 392 L 128 442 L 106 442 Z",
    "M 384 392 L 406 392 L 406 442 L 384 442 Z",
    "M 420 410 L 442 410 L 442 442 L 420 442 Z",
];

/// The greyscale mark, drawn in one tint (icons::logo).
pub const PATHS: &[&str] = &[CENTER, RIND, SLICES[0], SLICES[1], SLICES[2], SLICES[3]];
