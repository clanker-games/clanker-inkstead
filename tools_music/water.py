"""The river of Inkstead: writes assets/river.wav, twelve seconds that go round.

    python tools_music/water.py

Python's standard library alone, a few seconds, and always the same bytes. Running water
is heard by its bubbles: each a small tone that starts at once, rises a hair and is gone
in hundredths of a second, the big ones low and longer. Here are some 130 a second over
the wash of the water itself, more and louder as the river laps at the bank and fewer
between. Layers of filtered noise in `sounds.toml` were tried first and lay nearer a hiss.
"""

import math
import random
import struct
import wave
from pathlib import Path

RATE = 22050
SECONDS = 12.0
OUT = Path(__file__).resolve().parent.parent / "assets" / "river.wav"

BUBBLES = 140  # a second, before the lapping thins them
PITCH = (380, 1500)  # of the biggest and the smallest, in hertz
WASH = 1.4  # the level of the water's own noise, against the bubbles'
WASH_HZ = 1200  # over which the wash falls away
LEVEL = -29.0  # dB, its mean energy a second


def main():
    rng = random.Random(7)
    count = round(SECONDS * RATE)
    bubbles = [0.0] * count

    # The lapping: three slow waves that fit the round a whole number of times.
    waves = [(rng.randint(a, b), rng.random() * math.tau) for a, b in ((1, 3), (4, 7), (8, 13))]

    def lapping(t):
        return 1 + 0.2 * sum(math.sin(math.tau * k * t / SECONDS + p) for k, p in waves) / 1.5

    t = rng.expovariate(BUBBLES)
    while t < SECONDS:
        if rng.random() < lapping(t) / 1.7:
            hz = PITCH[0] * (PITCH[1] / PITCH[0]) ** (rng.random() ** 1.5)
            decay = 0.018 * (500 / hz) ** 0.7 * rng.uniform(0.7, 1.3)
            level = rng.random() ** 3 * (500 / hz) ** 0.35  # most are faint
            rise = 0.015 * rng.uniform(0.3, 1.6)
            swell = 0.0025 * RATE * (500 / hz) ** 0.3
            start, angle = int(t * RATE), rng.random() * math.tau
            for n in range(int(7 * decay * RATE)):
                age = n / (decay * RATE)
                angle += math.tau * hz * (1 + rise * age) / RATE
                env = math.exp(-age) * (1 - math.exp(-n / swell))
                bubbles[(start + n) % count] += level * env * math.sin(angle)
        t += rng.expovariate(BUBBLES)

    # The wash, run round twice and the second time kept, so it has no seam.
    raw = [rng.gauss(0, 1) for _ in range(count)]
    wash = [0.0] * count
    k = 1 - math.exp(-math.tau * WASH_HZ / RATE)
    k_low = 1 - math.exp(-math.tau * 90 / RATE)
    one = two = low = 0.0
    for _ in range(2):
        for i, x in enumerate(raw):
            one += k * (x - one)
            two += k * (one - two)
            low += k_low * (two - low)
            wash[i] = (two - low) * lapping(i / RATE)

    def size(xs):
        return math.sqrt(sum(x * x for x in xs) / len(xs))

    a, b = 1 / size(bubbles), WASH / size(wash)
    whole = [a * x + b * y for x, y in zip(bubbles, wash)]
    scale = 10 ** (LEVEL / 20) / size(whole)
    with wave.open(str(OUT), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        f.writeframes(b"".join(struct.pack("<h", round(x * scale * 32767)) for x in whole))
    print(f"river.wav: {SECONDS:.0f} s  peak {max(map(abs, whole)) * scale:.2f}  level {LEVEL} dB")


if __name__ == "__main__":
    main()
