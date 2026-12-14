# Copilot task — TRIA Tune: live pitch display + responsive compact layout

Work on branch `tria-android-integrated` in this repository.

## Goal
Make only the two requested changes to the already-approved TRIA Tune interface. Preserve its existing graphite/black surface, cyan accents, typography, header, selector strip, side controls, Classic switch, advanced strip, and lower piano. Do not redesign it or restore the legacy Auto-Tune panel.

## 1. Replace the central Retune Speed dial with a live circular pitch monitor
- The center must display the actual vocal note detected from incoming audio, not a decorative animation or a fixed/demo note.
- Show note name and pitch deviation in cents; make it clear whether the detected pitch is flat, sharp, or centered.
- Reuse the existing YIN/Plumbline pitch tracking in the audio path.
- First trace how pitch estimates are produced and where the engine instance lives. Expose a minimal realtime-safe telemetry snapshot to the UI. Do not lock, allocate, or block in the audio callback. Prefer atomics or a suitable preallocated single-producer/single-consumer buffer.
- Display a neutral/no-pitch state during silence or when the tracker has no valid estimate.
- Add unit tests for Hz-to-note/cents conversion and telemetry behavior.
- Do not claim this is real-time until the displayed value is demonstrably sourced from the active audio engine.

## 2. Move Retune Speed to the right-hand controls
- Keep the existing Retune Speed parameter and interaction connected to its existing DSP parameter.
- Place its knob in the right-side Character area alongside Natural Vibrato. Keep the existing visual style and make the controls fit cleanly.
- Do not duplicate the parameter or change its meaning.

## 3. Make the whole panel compact and properly resizable
- Preserve the existing move handle/title bar and resize grip.
- Ensure the whole panel scales proportionally when resized: text, controls, hit areas, pitch monitor, selectors, advanced controls, and piano.
- No clipped controls or labels at the minimum supported size; adjust the minimum size if necessary for a usable layout.
- Check Android and desktop behavior; ensure the panel remains usable on a phone-sized workspace.

## Important current code locations
- Renderer: `crates/os-app/src/views/autotune.rs`
- UI state and persisted parameter mapping: `crates/os-app/src/autotune_ui.rs`
- App/window actions and audio integration: `crates/os-app/src/app.rs`
- Effect wrapper: `crates/os-engine/src/effects/autotune.rs`
- Pitch tracker: `crates/os-dsp/src/autotune_tracker.rs`
- Plumbline implementation is under `crates/os-dsp`; locate its module and trace the live detector output before adding telemetry.

## Do not introduce false controls
The current UI advanced strip maps to THROAT, TRANSPOSE, VOICE, and AMOUNT. Do not relabel VOICE/AMOUNT as DETUNE/TRACKING unless real corresponding DSP parameters exist and are correctly wired.

## Acceptance criteria
1. Singing into TRIA updates the central monitor with the actual detected note and cents deviation.
2. Silence shows no-pitch/neutral state.
3. Retune Speed is a working knob on the right.
4. Existing appearance remains otherwise unchanged.
5. Window can be moved and resized; content remains fully visible and interactive.
6. Tests/regression checks pass.
7. Android arm64 and arm32 APK builds complete; attach build results and a screenshot of the final UI.
