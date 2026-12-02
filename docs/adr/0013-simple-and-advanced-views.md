---
status: accepted (built)
---

# Simple and advanced views

The window has two views, picked with SIMPLE and ADVANCED at the top:

- **Simple** (the default) shows the Mode switch (Tremolo or Auto-pan), the LFO's shape, the Hz or SYNC switch with the Rate knob, Depth and Output. The graphs and the gain and meters are the same in both views.
- **Advanced** adds the Harmonic switch in the top bar, Smooth, Stereo phase and Crossover.

The view only changes what's drawn. Every parameter stays the same in both views: hidden ones keep their values, keep shaping the sound, and stay automatable. Switching views never changes the audio.

Rate and the Hz/SYNC switch stay in the simple view, although sync is a choice of how the rate is read: a synced rate hidden in the simple view would show a rate in Hz with no way to see the division. Mode stays in the simple view because it changes what the knobs do. Stereo phase stays advanced even though it's the defining control of the Stereo Bounce preset: the preset's name and the hidden-settings line below say what it changes.

When a control the simple view hides is shaping the sound, the simple view says so in orange under the Depth knob ("Also set in Advanced: Smooth, Stereo phase"). Clicking that line opens the advanced view. `TremoloParams::hidden_changes` decides what counts: Smooth only for the shapes with jumps in them, Stereo phase only in the tremolo (the auto-pan ignores it), Harmonic when it's on, and Crossover only while the harmonic mode is on, since it does nothing otherwise.

The view is saved with the session in a `#[persist = "advanced_view"]` field, not a parameter, so hosts don't list it among the automatable parameters.

## Considered Options

- **Hide the advanced controls behind a collapsible panel that grows the window:** hosts handle a plugin resizing itself unevenly, and the window size is the user's choice.
- **Reset the hidden controls when switching to simple:** switching views would change the sound, and switching back would lose settings.
- **A parameter for the view:** it would show up in the host's automation list, and automating a view makes no sense.
- **Put sync in the advanced view:** the Rate knob would show Hz for a synced session, hiding the division, and the warning would have to name Sync for the one control that decides what the knob means.
- **Open sessions saved before this change in the advanced view:** sessions don't record which view they were made in, so they can't be told apart from new instances. The hidden-settings warning covers them instead: a session that uses the harmonic mode or stereo phase opens in the simple view with those named.

## Consequences

- `advanced_view` is a saved identity like the parameter IDs: renaming it resets every saved session to the simple view.
- A new control has to be put in one view or the other. If it goes in the advanced view only, add it to `hidden_changes`.
- `simple_view_flags_hidden_controls_that_shape_the_sound` and `the_view_is_saved_with_the_session` cover the warning and the saving. How the views look is checked in the standalone (`docs/screenshots/`).
- The other plugins in the family can follow the same pattern: a persisted view flag, a fixed window size and a warning for hidden settings that are changed.
