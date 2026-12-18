# Bundled soundtrack and cues

These 13 original WAV masters are built from echo-core's deterministic
`narrative::wav` motifs using `tools/audio.py`. They are mono PCM16 at
22,050 Hz with the existing clip/loop durations, a 20 Hz high-pass filter,
5 ms edge fades and -3 dBFS peak normalization. No third-party samples.

The game embeds the files in the native executable and WASM module.
Players and ordinary Rust builds need no Python or asset server. The
optional desktop `ECHO_AUDIO_DIR` override still accepts compatible files.

To recreate after modifying the motifs, follow docs/PYTHON_TOOLING.md,
run `python tools/audio.py`, audition the generated files, then copy
approved replacements from `assets/generated/audio/` into this folder.
The game tests validate header, duration, endpoints and peak budget.
A conservative 0.65 gain before the existing independent settings/mix
controls provides additional headroom. Audible quality and simultaneous
cue levels still require a device playtest.
