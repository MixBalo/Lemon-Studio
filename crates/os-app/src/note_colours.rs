// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The piano roll's note colours: the sixteen colour groups (the note record's low nibble of byte 19). A group's
//! swatch is the applied theme's `NoteColor0..15` when it gives one, else the default pastel palette; group 0 draws
//! with the theme's own note tokens, the others derive their body, rim and label from their swatch.
// spec: ui/piano-note-properties.md §3, flp/events/patterns.md (note record, byte 19)

use os_theme::Palette;
use os_ui::Color;

use crate::app::State;

/// The default sixteen colour groups' swatches, group 0 first (numbered down the columns in the colour grid).
pub const SWATCHES: [u32; 16] = [
    0x9ed1a5, 0x9fd3ba, 0xa1d6d0, 0xa3cad8, 0xa5b8db, 0xa8a7de, 0xbca7de, 0xd1a7de, 0xdda7d6, 0xdba5c0, 0xd9a3a9,
    0xd6afa2, 0xd4c1a0, 0xd1d29e, 0xbdd19e, 0xa9d19d,
];

/// A note group's four drawing colours: body top and bottom, rim and label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteColours {
    pub top: Color,
    pub bottom: Color,
    pub rim: Color,
    pub text: Color,
}

/// The sixteen swatches now: the applied theme's `NoteColor0..15`, any it does not give from [`SWATCHES`].
pub fn swatches(s: &State) -> [Color; 16] {
    let theme = s.fl_theme().note_colors;
    std::array::from_fn(|i| {
        theme
            .get(i)
            .copied()
            .unwrap_or_else(|| Color::rgb(SWATCHES[i]))
    })
}

/// The sixteen colour groups' drawing colours: group 0 is the theme's own note palette, the others take their swatch
/// as the body top and derive the gradient, rim and readable label from it.
pub fn palettes(s: &State, t: &Palette) -> [NoteColours; 16] {
    let swatches = swatches(s);
    std::array::from_fn(|i| {
        if i == 0 {
            return NoteColours { top: t.note_top, bottom: t.note_bottom, rim: t.note_rim, text: t.note_text };
        }
        let top = swatches[i];
        let bottom = top.shade(-0.14);
        let rim = top.shade(-0.55);
        let (_, _, l) = top.hsl();
        let text = if l > 0.5 { top.shade(-0.70) } else { top.shade(0.85) };
        NoteColours { top, bottom, rim, text }
    })
}

/// The swatch of group `group` (0..15) now.
pub fn swatch(s: &State, group: u8) -> Color {
    swatches(s)[usize::from(group & 0x0F)]
}

/// The body colour of group `group` (its tab and overview dash): its top mixed toward its bottom, as the tab drew
/// group 0 before the groups had colours.
pub fn tab_colour(s: &State, t: &Palette, group: u8) -> Color {
    let p = palettes(s, t)[usize::from(group & 0x0F)];
    p.top.mix(p.bottom, 0.6)
}
