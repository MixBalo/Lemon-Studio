# Pull request drafts

Topic branches for the `automation-recording-gaps` work. Every branch is cut from `upstream/main` at
`6fae274b` (Merge pull request #510) and pushed to the fork `origin` (`https://github.com/MixBalo/Lemon-Studio.git`).
No pull request has been opened against `upstream` and nothing here was force-pushed.

Each branch was cherry-picked from the integration branch `automation-recording-gaps` and verified in the later
verification pass: every branch was checked out and passed `cargo build --workspace --locked` and
`cargo test --workspace --locked` on its own (24/24 branches). The integration branch also passed the full workspace
debug and release suites: 2,844 passed, 0 failed, 131 ignored each.

AI-assisted disclosure for every branch: the changes were drafted and tested with an AI coding agent (OpenCode) and
reviewed against the repository's tests and specifications. Clean-room statement for every branch: the code was
written from the repository's own source, tests, and the project's specifications; no proprietary source or binary
was decompiled or copied. `.flp` and `.lemon` files are preserved by the existing format code unless a branch's
description says a format change was tested.

## `fix/mixer-delete`

**Title:** Mixer: Delete asks, then deletes the selected tracks and the mixer gets shorter (#488)
**Branch:** `fix/mixer-delete` (commit `e5d004b8`)
**Broken:** Mixer track Delete removed only the track at the mouse / did not ask and did not shorten the mixer.
**Changed:** Mixer Delete confirms when needed, deletes all selected tracks, and shrinks the mixer; undo and the
control-plane tests follow the new selection. `.flp`/`.lemon` files keep their mixer layout.
**Proving test:** `os-app` mixer/control delete tests (`cargo test -p os-app --lib`, 1,164 passed, 0 failed,
27 ignored on the branch); `delete_channel_remembers_ok_and_skips_the_box_when_off` and the new control tests.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/midi-double-note`

**Title:** MIDI input: a note-on that arrives twice records one note, not a zero-length one over it
**Branch:** `fix/midi-double-note` (commit `86a5cf6a`)
**Broken:** A duplicated note-on could write a second, zero-length note over the first while recording.
**Changed:** `os-session/src/midi_notes.rs` recognises a repeated note-on for the same key and keeps the first
note instead of stacking a zero-length one.
**Proving test:** `cargo test -p os-session --lib` (212 passed, 0 failed, 27 ignored on the branch), including the
duplicate note-on tests in `midi_notes`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/browser-over-windows`

**Title:** Browser: the docked browser stays over the windows, as plugin windows already were (#479)
**Branch:** `fix/browser-over-windows` (commits `29e5e06d`, `49232746`)
**Broken:** A docked browser could be covered by floating windows; the window-move test did not keep the mixer
clear of the browser.
**Changed:** The browser is painted after the workspace windows and gets the corresponding input hit order; the
window-move test keeps the mixer clear of it.
**Proving test:** `cargo test -p os-app --lib browser_` (30 passed on the branch), including
`browser_stays_over_windows` and the window move test.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/reversed-sample-waveform`

**Title:** Lemon Sampler: the zoomed-out waveform covers every peak; playlist and rack draw reversed samples mirrored (#502)
**Branch:** `fix/reversed-sample-waveform` (commits `b66797a4`, `19209bc0`)
**Broken:** At zoomed-out sizes the sampler waveform skipped peaks, and a channel whose sample is reversed still
drew its playlist/rack waveform forward.
**Changed:** The waveform peaks are aggregated over every frame; playlist and rack waveforms mirror when the
channel's sampler reverses its sample. `.lemon` state still round-trips.
**Proving test:** `cargo test -p lemon-sampler reversed` and `cargo test -p os-app --lib reversed` (5 passed),
including `a_reversed_sample_draws_mirrored`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/menu-view-entries`

**Title:** Menus: VIEW's window entries work when a frame is drawn before the release
**Branch:** `fix/menu-view-entries` (commit `d355737b`)
**Broken:** On Linux, a frame drawn between pressing and releasing a VIEW menu entry closed the menu before the
release, so Browser/Mixer toggles did nothing.
**Changed:** VIEW window entries stay open until their release and then toggle the window and close the menu.
**Proving test:** `cargo test -p os-app --lib view_menu_entries_act_with_a_frame_between_press_and_release`
(1 passed on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/esc-focused-window`

**Title:** Windows: Esc closes the focused window, as its close button does
**Branch:** `fix/esc-focused-window` (commit `474ce8b4`)
**Broken:** Esc did not close the focused docked window (an open menu still took the first Esc, then the window
in front stayed open).
**Changed:** Esc first closes an open menu, then closes the focused window (the playlist stays), matching the
window's close button.
**Proving test:** `cargo test -p os-app --lib esc_closes_the_focused_window` (1 passed on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/browser-scroll-quick`

**Title:** Browser: scrolling a big search stays quick; rows stop their hit at the list's edge
**Branch:** `fix/browser-scroll-quick` (commits `89c8333b`, `24902073`, `da544d79`)
**Broken:** Scrolling a search with thousands of rows became slower the further down it went; row hits extended
past the list's edge and a browser waveform test depended on the wall clock.
**Changed:** The wheel uses the limit the last paint measured (the paint still clamps after row changes); row hit
areas stop at the list edge; the waveform test freezes the clock.
**Proving test:** `cargo test -p os-app --lib browser` (48 passed on the branch), including
`browser_wheel_clamps_to_the_painted_limit` and `scrolled_rows_leave_the_tabs_clickable`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/rack-filter-group`

**Title:** Rack filter: new, cloned, audio-clip and loaded-state channels join the shown filter group
**Branch:** `fix/rack-filter-group` (commits `d81b72be`, `9d290b1e`, `82b517f4`)
**Broken:** With a named group filter shown, adding an audio clip channel, loading a channel state or cloning a
channel could leave the new channel hidden, because it had no group or the saved group index belonged to another
project.
**Changed:** New and cloned channels join the group the display filter shows; loaded channel states join it too
instead of trusting the file's group index. The branch also includes the shared prerequisite commit `d81b72be`
(shortcuts and CLAP fine-pitch tuning, also present in `feat/clap-tuning`) because these fixes build on it.
**Proving test:** `cargo test -p os-app --lib rack::tests` (67 passed on the branch), including
`new_and_cloned_channels_stay_visible_under_a_filter`, `audio_clip_channels_stay_visible_under_a_filter` and
`loaded_channel_states_stay_visible_under_a_filter`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/automation-make-unique`

**Title:** Automation clips can be made unique
**Branch:** `feat/automation-make-unique` (commit `48ec2810`)
**Broken:** Make unique on an automation clip did not copy its automation channel, so editing the copy changed the
original curve and targets.
**Changed:** Make unique clones the automation channel (curve, targets, name with ` #2`), points the clip at the
copy and leaves the original alone, one undo step.
**Proving test:** `cargo test -p os-app --lib automation_clip_make_unique_copies_its_channel` (1 passed on the
branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/missing-fl-plugins`

**Title:** Missing files: report original plugins that have no Lemon version
**Branch:** `fix/missing-fl-plugins` (commit `51ed8bf8`)
**Broken:** Channels and slots for original plugins with no Lemon recreation were silent/dry without being listed as
missing or explained.
**Changed:** The missing-files box reports them as "(no Lemon version)" while keeping the project data intact.
**Proving test:** `cargo test -p os-app --lib fl_plugins_without_a_lemon_version_are_reported` (1 passed on the
branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/clap-tuning`

**Title:** CLAP tuning: tuning expressions, VST3 `takes_tuning`, and a per-plugin pitch-bend override
**Branch:** `feat/clap-tuning` (commits `1f561d28`, `fc6dca95`, `3ddc4faa`)
**Broken:** CLAP instruments that take tuning expressions were tuned by moving whole semitones as keys; VST3
`takes_tuning` did not follow the controller's tuning expression; a CLAP plugin declaring a note port but ignoring
tuning lost fine pitch.
**Changed:** CLAP instruments use tuning expressions, VST3 honours the controller's tuning expression, and the
plugin window menu offers "Use pitch bend for tuning" (saved per plugin in `plugins.json`). Includes the shared
prerequisite commit `1f561d28` (also in `fix/rack-filter-group`).
**Proving test:** `cargo test -p os-clap` (37 passed on the branch), including
`tuning_pitch_bend_override_uses_midi_bend` and `glides_are_tuning_expressions_or_pitch_bend`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/rack-loop-lengths`

**Title:** Rack loop lengths are heard in playback, not dead controls
**Branch:** `fix/rack-loop-lengths` (commit `7faaca6a`)
**Broken:** The rack's loop length controls changed stored values but playback ignored them.
**Changed:** Loop lengths are applied in playback and the related tests and status text follow the live behaviour.
**Proving test:** `cargo test -p os-app --lib loop_lengths_follow_the_pattern_shown` (1 passed on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/record-more-automation`

**Title:** Record more automation controls and send points; main pitch automation
**Branch:** `fix/record-more-automation` (commits `df114579`, `d5b75fa8`)
**Broken:** Several controls (including main pitch) did not record automation or record send points, and the
unrecorded LED gestures were not documented.
**Changed:** The controls and send points record into automation clips/pattern events; main pitch automation is
recorded; documentation lists the remaining LED gestures.
**Proving test:** `cargo test -p os-app --lib record_ui` (28 passed on the branch), including
`records_channel_knobs`, `records_channel_strip_requests` and `records_and_replaces_in_pat_mode`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/export-resampling`

**Title:** Send the export's resampling window to Lemon Sampler channels
**Branch:** `feat/export-resampling` (commit `4bbffde7`)
**Broken:** The Export form's interpolation points reached the engine's own voices and the post-mix converter but
not hosted Lemon Sampler channels.
**Changed:** A 10-byte hostlink SysEx message (`F0 7D 4C 02` + five 7-bit points + `F7`) sets the sampler's
offline resampler width; `os-dsp` takes an explicit width and `os-plugkit::hostlink` carries the message. `.flp`
and `.lemon` files are unchanged.
**Proving test:** `cargo test -p os-app --lib the_export_resampling_choice_reaches_lemon_sampler` and
`cargo test -p os-hostlink -p os-plugkit -p os-dsp` (all passed on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/inert-controls`

**Title:** Grey out inert controls with hints instead of letting them look live
**Branch:** `fix/inert-controls` (commits `c783ed0c`, `47652b90`, `ab75dc6d`, `b1943ec1`)
**Broken:** Eleven stored-but-inert settings, the piano roll Release lanes/graph editor Rel tab, and Loop all
channels looked live but changed nothing heard; Hide plugin window strip was not wired by default.
**Changed:** Those controls are greyed with a "not available yet" hint; Hide plugin window strip is wired by
default and new plugin windows honour it.
**Proving test:** `cargo test -p os-app --lib release_lane`, `loop_all_channels` and `stored_only_checks` (all
passed on the branch), including `event_panel_release_lane_is_greyed_out`,
`loop_all_channels_menu_entry_is_greyed_out` and `stored_only_checks_are_greyed_out`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/consolidate-keeps-clips`

**Title:** Test: Consolidate mutes every source clip and undoes in one step
**Branch:** `fix/consolidate-keeps-clips` (commit `96a3a184`)
**Coverage gap:** There was no test pinning the whole selection's mute state and one-step undo for Consolidate.
**Changed:** Adds the regression test covering every source clip and one undo step (no production code change; no
product bug is claimed here).
**Proving test:** `cargo test -p os-app --lib consolidate_mutes_every_source_and_undoes_in_one_step` (1 passed on
the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `test/automation-add-clip-links`

**Title:** Test: ADD > Automation clip creates a linkable clip whose targets can be edited
**Branch:** `test/automation-add-clip-links` (commit `e1190b56`)
**Coverage gap:** The ADD > Automation clip path and its Target links list (add/delete/locate) were not pinned end
to end by a test.
**Changed:** Adds the end-to-end regression test for an unlinked ADD-created clip, moving a control to add a
target, and deleting it (no production code change; no product bug is claimed here).
**Proving test:** `cargo test -p os-app --lib add_automation_clip_links_targets` (1 passed on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/note-colours`

**Title:** Piano roll: pick, show and select note colour groups
**Branch:** `feat/note-colours` (commit `aee5972e`)
**Broken:** The piano roll's note-colour tab was greyed out, notes ignored their colour group, and only the
default group's colour was drawn.
**Changed:** The colour tab opens a 16-group palette and sets new notes' colour group; notes draw with their
group's palette (theme `NoteColor0..15` when present, otherwise the default swatches); Shift+C selects the current
colour group; Note Properties uses the same swatches.
**Proving test:** `cargo test -p os-app --lib piano_colour_tab_picks_shows_and_selects_colour_groups` (1 passed on
the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/hover-tooltips`

**Title:** Show a hover tooltip beside the cursor after a short rest
**Branch:** `feat/hover-tooltips` (commit `67689d4b`)
**Broken:** There were only the hint bar/message, no cursor tooltip for controls.
**Changed:** After 0.5 s resting on a control, a tooltip bubble shows the control name and its value/hint; moving,
pressing, or opening a menu hides it. Large background areas (playlist/piano grid, scrollbars, etc.) do not show
one, and idle ticks drive the delay without keeping animations running.
**Proving test:** `cargo test -p os-app --lib hover_tooltip_waits_then_shows_and_hides` and
`deleted_clips_ripple_away` (both passed on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/controller-links-ui`

**Title:** Create internal controller links from the Remote control box
**Branch:** `feat/controller-links-ui` (commits `f319e161`, `5f191ed9`)
**Broken:** Controller links from imported projects played, but the app could not create one; the Internal
controller chooser only listed automation clips.
**Changed:** The Internal controller chooser lists the project's Peak Controller outputs (Peak+LFO, Peak, LFO) and
Formula Controller output, cycles through clips and outputs, and Accept writes a `ControllerLink` (source slot,
output, target) with one undo step. Remove conflicts clears the control's other controller links and automation-clip
targets in the same undo step, and removes its MIDI link (the MIDI link removal is not part of the undo snapshot, as
in the existing automation-clip Internal controller path). Controller links are written through `os-session`'s edit
module.
**Proving test:** `cargo test -p os-app --lib auto_targets` (11 passed on the branch), including
`internal_controller_links_a_controller_output` and `internal_controller_remove_conflicts`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/clip-properties-window`

**Title:** Add the audio clip properties window
**Branch:** `feat/clip-properties-window` (commit `af380bc3`)
**Broken:** Per-clip pitch, fine pitch, pan and reverse had keys/menu entries but no editor window; Show clip
properties (Alt+double-click by default) opened nothing.
**Changed:** Adds the floating Clip properties window (Alt+double-click or clip menu's Clip properties...): pitch
±1 semitone, fine pitch ±1 cent, pan in 5% steps, reverse and Reset, each control one undo step. The window closes
when its clip disappears or another arrangement is shown; per-clip settings still round-trip through `.lemon` and
export.
**Proving test:** `cargo test -p os-app --lib clip_properties_window_edits_and_resets` and
`audio_clip_double_click_follows_manage_shortcuts` (both passed on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `feat/merge-audio-clips`

**Title:** Merge adjacent audio clips from one sample
**Branch:** `feat/merge-audio-clips` (commits `b9948401`, `23aedda3`)
**Broken:** Edit had no Merge audio clips; adjacent slices of one sample stayed separate clips.
**Changed:** Edit ▸ Merge audio clips merges selected audio clips on one track that touch in time and in the sample
with the same settings, preserving the combined window in one undo step. Clips with gaps, different samples or
different pitch/pan/reverse/fades are refused with a message. The Edit menu test is updated for the new entry.
**Proving test:** `cargo test -p os-app --lib merge_audio_clips` and `clip_props::tests::menu_entries` (both passed
on the branch).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `fix/frames-idle-gap`

**Title:** Frames: 4 ms idle gap only on Windows, 1 ms elsewhere; X11 plugin windows follow Main GUI scaling (#496)
**Branch:** `fix/frames-idle-gap` (commit `43b9d8bc`)
**Broken:** The 4 ms idle frame gap applied on every platform and X11 plugin windows did not follow the main GUI
scale.
**Changed:** The idle gap is Windows-only (1 ms elsewhere) and X11 plugin windows scale with Main GUI scaling.
**Proving test:** `cargo test -p lemonstudio` (14 passed on the branch), including `idle_gap_is_windows_only` and
`main_gui_scaling_replaces_the_monitor_scale`.
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.

## `chore/test-fixtures`

**Title:** Fixture-gated tests: ignore without fixtures, fail clearly, freeze flaky clocks
**Branch:** `chore/test-fixtures` (commits `74190ed1`, `daf2437e`, `4dd9ae0f`, `8413ac40`, `e45532d6`, `6f9bd77d`,
`c455b699`)
**Broken:** Tests needing fixtures or bundled plugins could pass silently with no fixture, or fail unclearly when
run without one; two UI tests could flake with the wall clock; `State.maximized` was unused.
**Changed:** Fixture-gated tests are ignored without their fixture and fail clearly if run without it; reverb
calibration and bundled-plugin tests are marked ignored; browser-waveform and file-dialog tests freeze the clock;
the unused field is removed.
**Proving test:** `cargo test -p os-app --lib file_dialog`, `cargo test -p os-clap -p os-vst3` (all passed on the
branch; bundled-plugin tests report ignored with their reason).
**AI-assisted:** yes (OpenCode). **Clean-room:** yes.
