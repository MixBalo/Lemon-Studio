// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The export's resampling window: how Lemon Studio tells a Lemon instrument the width the Export form's Resampling
//! choice asks for, so a hosted sampler resamples its sample the way the export's own voices do (spec:
//! audio/export.md §3 "Resampling"). 0 is live playback's own width (the ratio's, 16 to 512 frames either side).
//!
//! Transport: one MIDI SysEx message on the plugin's note port, at the start of the first block of an export and again
//! after the plugin is activated, then once more with 0 when the export ends. The width travels as five 7-bit groups of
//! its integer, so it arrives exactly. 0x7D is MIDI's manufacturer id for non-commercial use: a plugin that does not
//! know the message ignores it.
//!
//! Spec: `plugins/host-link.md` "Export resampling". This is a Lemon Studio design, not FL's protocol.
// spec: plugins/host-link.md

/// Bytes of the message: `F0 7D 4C 02`, the width as 5 data bytes, `F7`.
pub const LEN: usize = 10;

/// The message's first four bytes: SysEx, the non-commercial id, `L`, message 2 (export resampling).
const HEAD: [u8; 4] = [0xF0, 0x7D, b'L', 2];

/// The message for an export's resampling window in points (`0`: the ratio's own, live playback).
pub fn encode(points: u32) -> [u8; LEN] {
    let mut m = [0u8; LEN];
    m[..4].copy_from_slice(&HEAD);
    for (k, b) in m[4..9].iter_mut().enumerate() {
        *b = ((points >> (7 * k)) & 0x7F) as u8;
    }
    m[9] = 0xF7;
    m
}

/// The width of an export-resampling message; None for any other message.
pub fn decode(m: &[u8]) -> Option<u32> {
    if m.len() != LEN || m[..4] != HEAD || m[9] != 0xF7 || m[4..9].iter().any(|&b| b > 0x7F) {
        return None;
    }
    Some(m[4..9].iter().enumerate().fold(0, |bits, (k, &x)| bits | u32::from(x) << (7 * k)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_crosses_exactly() {
        for p in [0, 2, 27, 64, 512, u32::MAX] {
            let m = encode(p);
            assert!(m[1..9].iter().all(|&b| b <= 0x7F), "data bytes");
            assert_eq!(decode(&m), Some(p));
        }
        // A channel-levels message is not one, nor is a truncated one.
        let mut other = encode(64);
        other[3] = 1;
        assert_eq!(decode(&other), None);
        assert_eq!(decode(&encode(64)[..9]), None);
        assert_eq!(decode(&crate::levels::encode(1.0, 0.0)), None);
    }
}
