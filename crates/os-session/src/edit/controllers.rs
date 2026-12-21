// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The session's half of `crate::auto_targets`: the project's internal controller links (spec:
//! flp/events/automation.md "Controller links"), apart from the interface.

#![allow(deprecated)] // writes the project directly (`crate::locked`; control-plane step 14 removes this)

use os_model::ControllerLink;

/// Makes the project's controller links `links`; true when they changed.
pub fn set_links(s: &mut crate::session::Session, links: Vec<ControllerLink>) -> bool {
    let changed = s.project.write_if(|p| {
        if p.controller_links == links {
            return false;
        }
        p.controller_links = links;
        true
    });
    if changed {
        s.dirty = true;
    }
    changed
}