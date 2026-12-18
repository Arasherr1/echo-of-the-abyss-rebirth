"""Render core motifs to 22.05 kHz mono WAV and master each clip to -3 dBFS."""
from io import BytesIO
from pathlib import Path

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, sosfiltfilt

import echo_py

OUT = Path(__file__).resolve().parents[1] / "assets/generated/audio"
RATE = 22050
PEAK = round(32767 * 10 ** (-3 / 20))


def render(output=OUT):
    output.mkdir(parents=True, exist_ok=True)
    sos = butter(2, 20, "highpass", fs=RATE, output="sos")
    for i, name in enumerate(echo_py.SOUNDS):
        rate, pcm = wavfile.read(BytesIO(echo_py.wav(i)))
        if rate != RATE or pcm.ndim != 1 or pcm.dtype != np.int16:
            raise ValueError(f"{name}: expected mono PCM16 at {RATE} Hz")
        samples = sosfiltfilt(sos, pcm.astype(np.float64))
        fade = np.linspace(0., 1., round(rate * .005))
        samples[:len(fade)] *= fade
        samples[-len(fade):] *= fade[::-1]
        peak = np.max(np.abs(samples))
        if not np.isfinite(peak) or peak == 0:
            raise ValueError(f"{name}: silent or non-finite audio")
        mastered = np.rint(samples * (PEAK / peak)).astype("<i2")
        dest = output / f"{name}.wav"
        wavfile.write(dest, RATE, mastered)
        saved_rate, saved = wavfile.read(dest)
        if saved_rate != RATE or saved.dtype != np.int16 or not np.array_equal(saved, mastered):
            raise ValueError(f"{name}: WAV round trip failed")
        print(f"{dest.name:14} {len(saved) / RATE:5.2f} s  {np.abs(saved).max()} peak")


if __name__ == "__main__":
    render()
