// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The audio clip's Clip properties window: its own pitch (semitones and fine cents), pan and reverse, with Reset.
// spec: ui/playlist-clip-properties.md §1–§2

use os_ui::{Font, Rect};

use super::strum::{label, led};
use super::{FrameInfo, Look};
use crate::app::{Action, State, Ui, Win};
use crate::clip_props::Act;
use crate::icons::{self, Icon};

/// The window's size.
pub const SIZE: (f32, f32) = (300.0, 204.0);

pub fn rect(s: &State) -> Rect {
    Rect::new(s.clip_props.pos.0, s.clip_props.pos.1, SIZE.0, SIZE.1)
}

pub fn bounds(s: &State) -> Rect {
    rect(s).outset(1.0)
}

fn pitch_text(semitones: i32, cents: i32) -> String {
    if semitones == 0 && cents == 0 {
        "0 st".into()
    } else if cents == 0 {
        format!("{semitones:+} st")
    } else {
        format!("{:+.2} st", f64::from(semitones) + f64::from(cents) / 100.0)
    }
}

fn fine_text(cents: i32) -> String {
    if cents == 0 { "0 ct".into() } else { format!("{cents:+} ct") }
}

fn pan_text(pan: f32) -> String {
    let p = (pan * 100.0).round() as i32;
    match p {
        0 => "Center".into(),
        p if p < 0 => format!("{}% left", -p),
        p => format!("{p}% right"),
    }
}

pub fn paint(ui: &mut Ui, s: &State, _f: &FrameInfo) {
    let t = ui.t;
    let win = rect(s);
    let (x0, y0) = (win.x, win.y);
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let lemon = super::lemon(ui);
    let (bg, line) = (t.s(0x2f3335), t.s(0x16191a));
    if lemon {
        os_ui::kit::lemon::outlined(ui.c, win, os_ui::kit::lemon::r_panel(t), line, bg);
    } else {
        ui.c.fill_rect(win, line);
        ui.c.fill_rect(win.inset(1.0), bg);
    }
    ui.hit(win, Action::Swallow, "");
    ui.hit(at(1.0, 1.0, win.w - 30.0, 26.0), Action::WinDrag(Win::ClipProps), "");
    let Some(c) = crate::clip_props::shown(s) else { return };
    let tf = Font::new(17);
    let name = crate::playlist::source_name(&s.session, c.source);
    let head = "Clip properties - ";
    let hw = ui.c.text_width(tf, head);
    label(ui, tf, x0 + 7.0, y0 + 15.0, -1, t.text, head);
    ui.c.text_clip(tf, x0 + 7.0 + hw, y0 + 6.0, win.w - 44.0 - hw, t.text, &name);
    let close = at(win.w - 20.0, 10.0, 10.0, 10.0);
    let hov = ui.hit(close.outset(4.0), Action::CloseWin(Win::ClipProps), "Close");
    icons::draw(ui.c, Icon::Close, close.outset(1.0), if hov { t.tx(0xffffff) } else { t.glyph });

    let lf = Font::new(15);
    let step = |ui: &mut Ui, r: Rect, act: Act, text: &str, hint: &'static str| {
        let hov = ui.hit(r, Action::ClipProp(act), hint);
        super::button_face(ui, r, if hov { Look::Hover } else { Look::Off });
        label(ui, Font::new(16), r.cx(), r.cy(), 0, if hov { t.tx(0xffffff) } else { t.text }, text);
    };
    let row = |ui: &mut Ui, y: f32, title: &str, value: &str, down: (Act, &'static str), up: (Act, &'static str)| {
        label(ui, lf, x0 + 16.0, y0 + y, -1, t.text, title);
        let box_ = at(86.0, y - 11.0, 128.0, 22.0);
        ui.c.fill_rect(box_, t.s(0x3a3f42));
        ui.c.fill_rect(box_.inset(1.0), t.s(0x23272a));
        label(ui, Font::new(14), box_.cx(), box_.cy(), 0, t.tx(0xe8e8e8), value);
        ui.hit(box_, Action::Swallow, "");
        step(ui, at(220.0, y - 11.0, 26.0, 22.0), down.0, "-", down.1);
        step(ui, at(250.0, y - 11.0, 26.0, 22.0), up.0, "+", up.1);
    };
    row(
        ui,
        54.0,
        "Pitch",
        &pitch_text(c.pitch_semitones(), i32::from(c.props.cents)),
        (Act::Pitch(-1), "Pitch one semitone down"),
        (Act::Pitch(1), "Pitch one semitone up"),
    );
    row(
        ui,
        86.0,
        "Fine",
        &fine_text(i32::from(c.props.cents)),
        (Act::Fine(-1), "Fine pitch one cent down"),
        (Act::Fine(1), "Fine pitch one cent up"),
    );
    row(
        ui,
        118.0,
        "Pan",
        &pan_text(c.clip_pan()),
        (Act::Pan(-1), "Pan left (5%)"),
        (Act::Pan(1), "Pan right (5%)"),
    );
    let rev = at(14.0, 140.0, 160.0, 20.0);
    let hov = ui.hit(rev, Action::ClipProp(Act::Reverse), "Reverse: play the clip backwards");
    led(ui, x0 + 24.0, y0 + 150.0, c.reversed(), hov, false);
    label(ui, lf, x0 + 36.0, y0 + 150.0, -1, if hov { t.tx(0xffffff) } else { t.text }, "Reverse");
    let reset = at(10.0, win.h - 36.0, 70.0, 26.0);
    let hov = ui.hit(reset, Action::ClipProp(Act::Reset), "Reset pitch, pan and reverse");
    super::button_face(ui, reset, if hov { Look::Hover } else { Look::Off });
    label(ui, Font::new(14), reset.cx(), reset.cy(), 0, if hov { t.tx(0xffffff) } else { t.text }, "Reset");
}
