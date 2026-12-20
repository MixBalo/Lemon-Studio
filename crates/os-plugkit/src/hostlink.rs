// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The messages Lemon Studio's audio side sends a Lemon instrument over the host link, as one SysEx message type: the
//! channel's levels and the export's resampling window (spec: plugins/host-link.md). Another host sends none.
// spec: plugins/host-link.md

use nih_plug::prelude::SysExMessage;

/// A host-link message.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HostLink {
    /// The channel's volume and pan (`os_hostlink::levels`).
    Levels(f32, f32),
    /// The export's resampling window in points (`os_hostlink::points`); 0: live playback's own width.
    Points(u32),
}

impl SysExMessage for HostLink {
    /// The longest of the messages' buffers.
    type Buffer = [u8; os_hostlink::levels::LEN];

    fn from_buffer(buffer: &[u8]) -> Option<Self> {
        if let Some((volume, pan)) = os_hostlink::levels::decode(buffer) {
            return Some(HostLink::Levels(volume, pan));
        }
        os_hostlink::points::decode(buffer).map(HostLink::Points)
    }

    fn to_buffer(self) -> (Self::Buffer, usize) {
        match self {
            HostLink::Levels(volume, pan) => (os_hostlink::levels::encode(volume, pan), os_hostlink::levels::LEN),
            HostLink::Points(points) => {
                let m = os_hostlink::points::encode(points);
                let mut out = [0u8; os_hostlink::levels::LEN];
                out[..m.len()].copy_from_slice(&m);
                (out, m.len())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_messages_cross_the_link() {
        for m in [HostLink::Levels(0.5, -0.25), HostLink::Points(64), HostLink::Points(0)] {
            let (buf, n) = m.to_buffer();
            assert_eq!(HostLink::from_buffer(&buf[..n]), Some(m));
        }
        // A message that is neither is not one.
        assert_eq!(HostLink::from_buffer(&[0xF0, 0x7D, 0x01, 0xF7]), None);
        assert_eq!(HostLink::from_buffer(&[]), None);
    }
}
