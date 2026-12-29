#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Fairy's sounds, cut from Zenless Zone Zero: the New Eridu set and the clicks
of her window. `zenless/` holds the clips they are cut from; HoYoverse owns
them, so they are for personal use and never for a build that is given out.

    fairy.wav     Fairy appearing, https://www.youtube.com/watch?v=xprvO3cTL6Y
    confirm.wav   a menu's confirm, https://www.myinstants.com/en/instant/zenless-zone-zero-confirm-83607/
    confirm2.wav  another, https://www.myinstants.com/en/instant/zenless-zone-zero-confirm-low-41607/

    uv run scripts/sounds/fairy.py
"""

from pathlib import Path

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, resample, sosfiltfilt

from synth import OUT, TARGETS, finish, write

CLIPS = Path(__file__).parent / "zenless"
SR = 48_000
# The clicks sit well under the dictation sounds.
CLICK_TARGET = -38.0


def cut(name, start=0.0, end=None, fade=0.02, speed=1.0):
    """A piece of a clip, its ends faded; under 1.0 is slower and lower."""
    rate, x = wavfile.read(CLIPS / f"{name}.wav")
    assert rate == SR and x.ndim == 1, name
    # Below this is only rumble, and it takes the loudness from the rest.
    x = sosfiltfilt(butter(2, 90, "high", fs=SR, output="sos"), x / 32768)
    x = x[int(start * SR) : None if end is None else int(end * SR)]
    x = resample(x, int(len(x) / speed))
    rise, fall = int(0.0005 * SR), int(fade * SR)
    x[:rise] *= np.linspace(0, 1, rise)
    x[-fall:] *= np.cos(np.linspace(0, np.pi / 2, fall)) ** 2
    return x


def eridu():
    low = cut("confirm", 0, 0.11, 0.04, speed=0.6)
    return {
        "start": cut("confirm", 0, 0.128, 0.05),
        "stop": cut("confirm2", 0, 0.17, 0.03),
        "cancel": cut("confirm2", 0, 0.17, 0.05, speed=0.72),
        # Fairy's last note, and all three.
        "done": cut("fairy", 1.94, 2.28, 0.2),
        "error": np.concatenate([low[: int(0.115 * SR)], low]),
        "success": cut("fairy", 1.44, 2.5, 0.35),
    }


def clicks():
    return {
        "press": cut("confirm2", 0.046, 0.1, 0.03),
        "on": cut("confirm", 0, 0.12, 0.05),
        "off": cut("confirm", 0, 0.12, 0.05, speed=0.8),
        "page": cut("confirm2", 0, 0.17, 0.03),
    }


def main():
    for name, build, target in [("eridu", eridu, None), ("fairy", clicks, CLICK_TARGET)]:
        print(name)
        for key, x in build().items():
            write(OUT / name / f"{key}.wav", SR, finish(x, target or TARGETS[key]))


if __name__ == "__main__":
    main()
