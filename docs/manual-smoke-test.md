# Manual smoke-test checklist

A short pass through the user-facing changes in a real build of Lemon Studio. Start with a new project or a copy of
a project you can throw away; keep a short WAV sample handy for the audio-clip checks.

## Hover tooltips

1. Start the app and rest the pointer on the toolbar's **Play** button, or on any knob, without moving it for about
   half a second.
   - **Expected:** a dark rounded tooltip appears beside the cursor with the control's name and its value or hint.
   - The hint bar, if enabled, still works independently.
2. Move the pointer to another control, click, or open a menu.
   - **Expected:** the tooltip disappears immediately.
3. Rest the pointer over the playlist grid, piano-roll grid or a scroll bar.
   - **Expected:** no tooltip appears over those large areas.
4. Move the pointer slightly on the same knob and hold still again.
   - **Expected:** the timer restarts; the tooltip returns only after the rest period.

## Clip properties window

1. Drag a WAV file from the browser onto the playlist to create an audio clip, then select it.
2. Hold **Alt** and double-click the clip (or right-click it and choose **Clip properties...**).
   - **Expected:** a floating window titled `Clip properties - <clip name>` opens with Pitch, Fine, Pan, Reverse and
     Reset.
3. Click **+** beside Pitch twice.
   - **Expected:** the value shows `+2 st`, the clip title shows the pitch, and each click is one undo step.
4. Click **+** beside Fine once and **+** beside Pan twice.
   - **Expected:** Fine shows `+1 ct`; Pan shows `10% right`.
5. Click the **Reverse** LED.
   - **Expected:** the LED lights; playing the clip plays it backwards.
6. Click **Reset**.
   - **Expected:** Pitch `0 st`, Fine `0 ct`, Pan `Center`, Reverse off; one undo step restores all previous values.
7. Press Ctrl+Z repeatedly, then delete the clip or show another arrangement.
   - **Expected:** undo reverses each control separately; the window closes when its clip is gone or the arrangement
     changes.

## Controller links

1. In the Mixer, right-click an empty effect slot and add **Lemon Peak Controller** (or open a project that already
   has one). Route a channel with sound to that track.
2. Right-click a target control, such as a channel volume knob or a mixer track volume knob, and choose
   **MIDI learn...**
   - **Expected:** the Remote control settings box opens with an **Internal controller** group.
3. Click the Internal controller combo until it shows the Peak Controller output you want, for example
   `Lemon Peak Controller (Mixer 2, slot 1) - Peak` (it cycles through automation clips, then controller outputs, then
   back to none).
4. Click **Accept**.
   - **Expected:** a status message says the control was linked to the controller; VIEW ▸ Remote control lists the
     link. Play audio through that track and the target knob moves with the Peak output.
5. Repeat with **Remove conflicts** ticked, choosing another controller for the same control.
   - **Expected:** the control leaves its previous controller link (and any automation-clip target or MIDI link); one
     Ctrl+Z restores the previous assignment.

## Note colours

1. Open the Piano roll on a pattern with a channel selected.
2. Click the coloured **note-colour tab** at the left of the slide/portamento toggles.
   - **Expected:** a 4 × 4 palette of numbered colour groups opens; the current group is outlined.
3. Click swatch **4**.
   - **Expected:** the palette closes and the tab takes group 4's colour.
4. Draw two notes on the grid.
   - **Expected:** both notes are drawn in group 4's colour, not the default group colour.
5. With the typing keyboard off (or on), press **Shift+C**.
   - **Expected:** only notes in the current colour group (group 4) are selected.
6. Double-click a note and change its colour in Note properties, then Accept.
   - **Expected:** the note redraws in the new group's colour; Ctrl+Z restores the old colour. If the active theme
     defines note colours, the palette and notes follow the theme's colours.

## Merge audio clips

1. Drag one WAV sample onto the playlist to make an audio clip.
2. Right-click the clip and choose **Chop into ▸ Beat**.
   - **Expected:** the clip becomes several adjacent beat-length clips on the same track.
3. Select all those pieces (Ctrl+A or drag a selection box around them) and choose **Edit ▸ Merge audio clips**.
   - **Expected:** the pieces become one clip spanning the original length, the message says
     `Merged N audio clips`, and playback/export is continuous. Ctrl+Z restores the separate pieces.
4. Make two clips with a gap in time (or with different pitch/pan/reverse settings) and run
   **Edit ▸ Merge audio clips**.
   - **Expected:** a refusal message explains that the clips must touch and play adjacent parts of the same sample
     with the same settings; nothing changes.

## Make unique automation

1. Right-click a knob or fader (for example a mixer track volume) and choose **Create automation clip**.
2. Place the automation clip on the playlist, then right-click it and choose **Make unique**.
   - **Expected:** a new automation channel named `<original name> #2` appears with the copied curve and targets; the
     clip now points at the copy.
3. Edit the copy's points or target links.
   - **Expected:** the original automation channel and its clip keep their old curve and targets.
4. Press Ctrl+Z.
   - **Expected:** the copy, its channel and the clip change are undone in one step.

## CLAP pitch-bend override

1. Add a CLAP instrument (for example **Lemon Sampler**) or open a project containing one, then open its plugin window.
2. Click the window's **menu arrow** (left of the gear in the title bar), then find **Use pitch bend for tuning** under
   **Parameters**, next to **Show all parameters**.
3. Click it.
   - **Expected:** the entry becomes ticked and the status message reports fine pitch via pitch bend.
4. Add another instance of the same plugin and open its window menu.
   - **Expected:** the setting is already ticked for the new instance.
5. Untick **Use pitch bend for tuning**.
   - **Expected:** the check clears and the status message reports fine pitch via tuning expressions again.

## Export abort and overwrite warning

### Overwrite warning

1. Choose **FILE ▸ Export audio** (Ctrl+R). Pick a folder and name where a file already exists, then click **Start**.
   - **Expected:** a **Confirm save as** warning says `<file> already exists. Do you want to replace it?`, with **No**
     focused.
2. Press Enter (or click **No**).
   - **Expected:** the Export form returns and the existing file is untouched.
3. Click **Start** again and answer **Yes**.
   - **Expected:** the existing file is replaced and the export completes.

### Abort

1. Start an export of a song long enough to show the progress panel, using a fresh output name.
2. While the **Exporting** panel shows progress, click its **Abort** button (top right) or press **Esc**.
   - **Expected:** the status says `Aborting the render...` and the render stops at the next block; the panel closes.
   - The file under the chosen name remains with the partial render, and other files are untouched.
3. Start another export afterwards.
   - **Expected:** the export works normally.
