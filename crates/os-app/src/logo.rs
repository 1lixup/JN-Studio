// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later

//! TRIA mark: three parallel diagonal bars, two silver and one orange.

pub const VIEW_W: f32 = 512.0;
pub const VIEW_H: f32 = 512.0;

pub const LABEL: &str = "";
pub const SHIMMER: &str = "";
pub const RECORD: &str = "";
pub const CENTER: &str = "";
pub const RIND: &str = "";
pub const SLICES: [&str; 4] = [
    "M 66 374 L 164 142 Q 168 132 179 132 L 239 132 Q 250 132 246 143 L 148 374 Q 144 384 133 384 L 73 384 Q 62 384 66 374 Z",
    "M 184 374 L 282 142 Q 286 132 297 132 L 357 132 Q 368 132 364 143 L 266 374 Q 262 384 251 384 L 191 384 Q 180 384 184 374 Z",
    "M 302 374 L 400 142 Q 404 132 415 132 L 475 132 Q 486 132 482 143 L 384 374 Q 380 384 369 384 L 309 384 Q 298 384 302 374 Z",
    "",
];

pub const PATHS: &[&str] = &[SLICES[0], SLICES[1], SLICES[2]];
