# After the alpha: designs and estimates

Items that [status.md](status.md) and [alpha-checklist.md](alpha-checklist.md) list as not done, and that are too large
to build in one change without halving them. Each has the code that would change, a design that fits what is there
now, and an estimate. The estimate is for one developer who knows the tree, working the way the rest of the project
does (a small commit per behaviour, a test with it, `cargo test --workspace` green before the next).

Measured on `automation-recording-gaps`, 2026-12-21. Done since the first list: export resampling reaches Lemon
Sampler channels through a hostlink message (commit `aa0aa5b5`, test `the_export_resampling_choice_reaches_lemon_sampler`),
so its design is no longer here.

## 1. Release velocity (the piano roll's Release lane)

**Today.** `Note.release` (a byte, 64 = the original's default) is read from and written to `.flp` notes, drawn and
edited in the piano roll's Release lane and in the graph editor, and copied by the note tools. Nothing plays it:

- The engine's scheduled note (`os_engine::engine::Sched`) carries velocity, pan, mod X / Y, fine pitch, colour and
  portamento, but not `release`. `push_note` drops it.
- The instrument events (`engine::notes::Event`) have no release field, and `Note::Off(u8)` carries only the key.
- `os_host::Instrument::note_off(&mut self, offset: u32, key: u8)` has no velocity parameter, and no format
  carries the note's release byte: `os-vst3` writes `NoteOffEvent { velocity: 0.0, .. }`, `os-vst2` hard-codes 64
  in the third MIDI byte, `os-clap` pushes `Kind::Off` with velocity 0, `os-native` answers
  `FPV_GetReleaseVelocity` with a constant 0.5.
- The six Lemon instruments (`lemon-sampler`, `lemon-3x-osc`, `citrus`, `smith`, `lemon-soundfont`, `lemon-slicer`)
  each take `note_off` and release their envelopes without looking at a velocity.

**Design.**

1. `os-model`: nothing (the field is already there and round-trips).
2. `os-engine::engine::Sched`: add `release: u8`, filled from `n.release` in `Sched::note`. It costs 1 byte per
   scheduled note.
3. `engine::notes`: add `release: f32` to `Event`, and make `Note::Off(u8)` into `Note::Off(u8, f32)` (or add
   `Off { key: u8, release: f32 }`). Every place that builds an off — cut groups (`Voices::release`), the song's end
   (`release_notes`), a looping pass's steps (`release_steps`), a choke — needs a value; the natural rule is "the
   release of the note that started the voice", which means `Voice` keeps it. Voices started by the engine's own
   previews or a live key use 64 (the model's default), so nothing changes for them.
4. `os-host::Instrument`: add `fn note_off_with(&mut self, offset: u32, key: u8, release: f32)` with a default that
   calls `note_off` (so every existing implementation keeps compiling and behaving), and have the engine call it.
   `Guarded` forwards it like the other methods.
5. Formats: `os-vst3` puts the value in `NoteOffEvent.velocity`; `os-clap` in `clap_event_note.velocity` on
   `CLAP_EVENT_NOTE_OFF`; `os-vst2` in the third MIDI byte; `os-native` returns it from
   `FPV_GetReleaseVelocity` for the voice. Each is a few lines plus a test in its `tests.rs`.
6. Lemon instruments: take the release in `note_off` and scale the envelope's release stage. `os-dsp::articulator`
   already has a per-record release; the simplest rule is to scale that release's length by `release / 64` (to be
   checked against the specs' sampler pages before wiring). That touches `plugins/*/src/dsp.rs` and their `Block`
   plumbing; each of the six instruments needs its own test.
7. Piano roll: no change — the lane already writes the byte. The status note "the engine reads no release velocity"
   comes out.

**Estimate.** 6–9 days. Engine and host plumbing 2 days with tests; the four formats 1–2 days (each has a test
harness already); the six Lemon instruments 3–4 days, and that is the part that can move: each has its own envelope
code and its own idea of a release stage. Risk: the VST2 third byte is a value 0–127 in a MIDI message, so a release
of 128 (the model allows it) has to clamp; and the offs built in `Voices::release`, `Voices::close` and the engine's
`release_notes` / `release_steps` each need a decision about which release they carry (the note's own, or 64 for a
song-end release).

## 2. The Misc tab's arpeggiator, echo delay, gate, time shift and tracking

**Today.** The model keeps every field (`Channel.misc`: `arp`, `echo`, `gate`, `shift`, `tracking`, `full_porta`;
`os-model/src/lib.rs` ~1015–1200), the Misc tab draws and edits them but greys them out
(`os-app/src/misc_page.rs` `works()`), and `Burn MIDI to ▸` already *computes* the arpeggiator's and the echo
delay's notes offline (`os-app/src/burn_midi.rs` `generate`, tested by `a_chord_arpeggio`, `echoes` and
`burning_an_arpeggio_into_the_current_pattern`). Playback ignores them.

**Design.** The burn path is the specification: the same functions that burn a pattern's arpeggio and echoes can
produce the notes the engine schedules, so the first step is to lift them out of `burn_midi.rs` into a session-side
module (say `os-session/src/misc_notes.rs`) that both the burn and `play_project_in` call. That gives the arpeggiator
and echo delay playback for free and guarantees burn and playback agree — the property the docs promise ("worked out
as the original plays them").

- **Arpeggiator:** per channel, expands each note into the chord/range/repeat/time/gate/direction sequence. The burn
  code already does the note generation; what playback needs on top is that a *held* live note arpeggiates too, which
  means the engine's live path (`Engine::note_on`/`note_off`) consults the same generator. That is the only part
  that is not a lift-and-shift.
- **Echo delay:** the burn code already emits the echoes; playback schedules them as extra notes with the feed's
  attenuation and the pan/mod/pitch offsets applied per echo. Those offsets need the note-level fields the engine
  already carries, so this is mostly plumbing.
- **Gate and time shift:** both are per-note timing/level changes on the scheduled note. `Sched` already has
  `swing`-style late/early handling and a `len`; gate multiplies `len`, shift moves the start within its step. Small
  once the Misc values reach the scheduler, which is the same plumbing the two above need.
- **Tracking:** the two tracking pages map a note's velocity (Vol) or key (Key) to a level/pan/pitch offset. It
  belongs in the note-level computation in `push_note`, next to the channel's own levels, so it applies to hosted
  instruments too (FL's tracking is a generator feature, so arguably only Lemon channels — a decision to make with a
  measurement against the original application before wiring it).

**Estimate.** 8–12 days. Lifting and sharing the burn generators 2 days; arpeggiator live playback 2–3; echo 1–2;
gate/shift 1; tracking 2–3 including the comparison with the original. The unknowns are the original's exact laws
for gate time, time shift and tracking — the specs describe them as pages, but the audit that produced `docs/status.md`
did not measure them, so expect a measurement pass against the original application's exports first (1–2 days of the
total).

## 3. Browser tags

**Today.** The browser's footer draws a greyed TAGS button (`crates/os-app/src/views/browser.rs`, the `ui.off` and
`ui.veil` pair), the options menu's "Load plugin tags" is a dead row (`crates/os-app/src/browser.rs`,
`dead("Load plugin tags", view::OPT_TAGS)`), and a test asserts neither is live. Rows carry files, folders, plugins
and project children; Favorites, the plugin database and find already work, but nothing groups rows by a tag and no
file stores one.

**Design.** Tags are browser metadata, not project data, so they belong beside Favorites in the user folder
(`browser_tags.json`, keyed by the resolved path or plugin identity, like `browser.rs`'s Favorites). The UI fits the
existing browser:

1. A tag list behind the footer's TAGS button: every tag and the count of matching rows, with an "all" row. A row
   menu entry adds or removes tags on the selected files/plugins; a small editor suggests existing tags and accepts a
   new one.
2. Filtering: a selected tag shows only its rows in the current tab and folder scope. Ctrl-clicking another tag
   narrows the result (AND); a plain click replaces the filter. The footer shows the active tag's name and a × that
   clears it.
3. Search: `tag:drums` and `tag:"bass loop"` in the existing find box, combined with the current name/path search.
   Tags are shown after the row name when a tag filter or the search uses them.
4. "Load plugin tags" (when it is on): read tags from the original's plugin database files, when their location and
   format are measured first. Until then it stays greyed. The "New" folder is a separate browser section and can
   reuse the same file watching the index already does.

Code: a new `crates/os-app/src/browser_tags.rs` for the store and matching, `browser.rs` for options, row menus and
search, `views/browser.rs` for the footer, tag list and row suffix, and `browser_index.rs` for the "New" rows. Tests:
saving and loading tags, filtering a tab, AND of two tags, `tag:` search, and the plugin-tags option staying greyed
without the interop.

**Estimate.** 4–6 days for file and plugin tags in Lemon Studio's own store; reading FL's plugin database tags adds
2–3 days of format work and measurement. No project-file change, so `.flp` and `.lemon` files stay untouched.

## 4. Merging audio clips beyond adjacent slices

**Today.** `playlist_merge::merge_audio` (Edit ▸ Merge audio clips) merges selected audio clips that are adjacent in
time and in the sample, on one track, with the same source and the same own pitch, pan and reverse, into one clip.
That covers chopped clips from `clip_chop`. It refuses clips with a gap, different samples or settings, fades/gain
that differ, and reversed clips, because one clip record cannot hold two fade curves or two source files.

**Design.** The general operation is a render, not a clip-record edit:

1. Use the existing `Tools ▸ Consolidate arranger selection` render path (`playlist::consolidate`), which already
   plays the selection through the engine (hosted plugins included) and writes a WAV.
2. In a new Merge mode, replace the selected source clips with the rendered clip on their track instead of muting
   them and putting the render on a free track. One undo step: `Command::SetClips` with the sources gone and the
   `AddAudioClip` result in place.
3. Keep the first clip's own pitch/pan/reverse out of the render (Consolidate renders them in), so the new clip has
   `ClipProps::default`; take the selection's start and length, and ask before writing when the render would be very
   long.

Code: `playlist_merge.rs` gets the fallback and the message, `playlist.rs` gains a render variant or a flag on the
existing one, and `playlist_render_done` places the clip. Tests: a mixed-props pair merges to one clip whose samples
are the two played in order, one undo step brings both back, and a cancelled render changes nothing.

**Estimate.** 2–3 days, mostly the render placement and its undo tests; the export path already exists.

## 5. Audio take lanes

**Today.** Loop recording puts each pass on its own playlist track and groups them under the lead track
(`os-session/src/loop_takes.rs`, `track_rec.rs`, `track_rec_ui.rs` `loop_passes_become_grouped_takes`). There is no
per-lane comping UI (choose which pass is heard by slicing passes together), which is what FL's take lanes give.

**Design.** The grouping already stores what a lane view needs: each pass's track, its WAV and its start. The work is
a view plus an edit model:

1. A track header affordance that expands a grouped take into lanes (the group's tracks drawn stacked in the
   playlist), collapsing back to the lead track.
2. A "comp" representation: either keep the passes as whole clips with per-clip mute (what the original does — the
   top lane wins where clips overlap) or cut the passes at the comp boundaries. The original's model is the first; it
   needs no new
   project data, only a rule in `play_project_in`/the engine about which clip of an overlapping stack sounds.
3. Slicing a lane at the playhead and promoting a region to the lead track.

**Estimate.** 7–10 days: the lane view and the comp rule 4–5, slicing/promotion 2–3, and the playlist's existing
clip edit commands need a "which lane" dimension through undo (the part that touches the most files).

## 6. Not estimated here

The modular graph editor, the pitch-correction and stem-separation tools, scripting (Control builder, Script output),
Audio Units hosting and the 32-bit CLAP/VST3 bridge are each a project of their own; `alpha-checklist.md` already
scopes them, and none is a small change to the current tree.
