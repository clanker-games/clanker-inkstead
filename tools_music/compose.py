"""The music of Inkstead: writes assets/tune_day.wav and assets/tune_town.wav.

    python tools_music/compose.py [day|town]

Python's standard library alone, some 20 seconds a tune. The same script always writes
the same bytes. Both tunes are made up for this game, in the manner of the 13th and
14th centuries: one line over open fifths, phrases that end open and then closed, and a
cadence that dips to the sixth below its last note.

A string is Karplus-Strong: a burst of noise going round a delay as long as the
string's period, a little of its highs lost each time round. The lute's body is four
resonances added to it, the pipe a few sines with breath, and the room a small one. A
tune goes round: whatever rings past its end is added to its start, and the body and
the room are run round twice and the second time kept, so there is no seam.
"""

import math
import random
import struct
import sys
import wave
from pathlib import Path

RATE = 22050
OUT = Path(__file__).resolve().parent.parent / "assets"
STEPS = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def hertz(name):
    """`A4` is 440 Hz. No sharps or flats: both tunes are on the white notes."""
    return 440.0 * 2 ** ((STEPS[name[0]] - 9 + 12 * (int(name[1]) - 4)) / 12)


# ---- Instruments: each adds a note into `out` from sample `at` ----


def string(out, at, hz, level, held, ring, soft, rng):
    """One string, plucked: `held` seconds until a finger damps it, `ring` its seconds
    down to a thousandth, `soft` from 0 to 1 how round the finger is."""
    period = RATE / hz
    # The share of the sample before, each time round: less of it the higher the string,
    # which goes round more often, so its partials last as a lower one's do.
    lose = 0.5 * (0.35 + 0.5 * soft) * min(1.0, (230 / hz) ** 1.6)
    w = 2 * math.pi * hz / RATE
    # What the low-pass holds the wave back by, in samples, and what an all-pass must
    # add so that the whole way round is one period, to the cent.
    held_back = math.atan2(lose * math.sin(w), (1 - lose) + lose * math.cos(w)) / w
    whole = int(period - held_back - 0.3)
    part = period - held_back - whole
    a = math.sin((1 - part) * w / 2) / math.sin((1 + part) * w / 2)
    gain_lp = math.hypot((1 - lose) + lose * math.cos(w), lose * math.sin(w))
    keep = min(0.9999, 10 ** (-3 / (ring * hz)) / gain_lp)

    # The pluck: one push that is the same for every string, and noise, which is not, both
    # rounded by the finger, with the comb of where it plucks.
    push = 0.6 * math.sqrt(period)
    burst, low, low2 = [], 0.0, 0.0
    round_by = 0.62 - 0.34 * soft
    for n in range(whole):
        low += round_by * (rng.uniform(-0.35, 0.35) + (push if n == 0 else 0.0) - low)
        low2 += round_by * (low - low2)
        burst.append(low2)
    place = max(1, int(whole * 0.21))
    burst = [burst[i] - 0.85 * burst[i - place] for i in range(whole)]
    mean = sum(burst) / whole
    burst = [b - mean for b in burst]
    size = math.sqrt(sum(b * b for b in burst) / whole) or 1.0
    line = [b / size * level for b in burst]

    count = int(min(held + 0.28, ring) * RATE)
    damp_from = int(held * RATE)
    fall = math.exp(-1 / (0.07 * RATE))  # the finger comes down on it
    one_less = 1 - lose
    before = ap_in = ap_out = 0.0
    env = 1.0
    i = 0
    end = len(out)
    for n in range(count):
        x = line[i]
        y = keep * (one_less * x + lose * before)
        before = x
        ap_out = a * (y - ap_out) + ap_in
        ap_in = y
        line[i] = ap_out
        i += 1
        if i == whole:
            i = 0
        if n > damp_from:
            env *= fall
        if n < 24:
            x *= n / 24
        if n > count - 200:
            x *= (count - n) / 200
        p = at + n
        if p < end:
            out[p] += x * env


def lute(out, at, hz, level, held, soft, rng):
    """A course: two strings a hair apart, as a lute's upper ones are."""
    ring = min(4.2, 2.9 * (260 / hz) ** 0.45)
    string(out, at, hz * 1.0005, level * 0.6, held, ring, soft, rng)
    string(out, at + 40, hz * 0.9995, level * 0.5, held, ring, soft, rng)


def pipe(out, at, hz, level, held, rng):
    """A soft wooden pipe: a few partials that come in one after another, a slow small
    wave in it once it is held, and breath."""
    count = int((held + 0.12) * RATE)
    stop = int(held * RATE)
    angle, low, band = 0.0, 0.0, 0.0
    env = 0.0
    up, down = 1 / (0.05 * RATE), math.exp(-1 / (0.035 * RATE))
    end = len(out)
    for n in range(count):
        t = n / RATE
        if n < stop:
            env += (1 - env) * up * 1.6
        else:
            env *= down
        wave_in = min(1.0, max(0.0, (t - 0.35) / 0.5))
        sway = math.sin(2 * math.pi * 4.6 * t)
        angle += 2 * math.pi * hz * (1 + 0.0028 * wave_in * sway) / RATE
        tone = (
            math.sin(angle)
            + 0.16 * env * math.sin(2 * angle)
            + 0.1 * env * env * math.sin(3 * angle)
        )
        low += 0.35 * (rng.uniform(-1, 1) - low)
        band += 0.08 * (low - band)
        breath = (low - band) * (0.09 + 0.25 * math.exp(-t / 0.03))
        p = at + n
        if p < end:
            out[p] += level * env * (1 + 0.05 * wave_in * sway) * (tone + breath)


# ---- The body, the room and the round ----


def round_twice(dry, filter_of):
    """`filter_of` gives a function of one sample; the second time round is kept."""
    step = filter_of()
    for x in dry:
        step(x)
    return [step(x) for x in dry]


def body():
    """The bowl and the table of a lute: four resonances over the bare strings."""
    parts = []
    for hz, q, gain in ((118, 5, 0.5), (215, 6, 0.55), (390, 5, 0.4), (760, 3, 0.25)):
        w = 2 * math.pi * hz / RATE
        alpha = math.sin(w) / (2 * q)
        a0 = 1 + alpha
        parts.append([alpha / a0 * gain, -2 * math.cos(w) / a0, (1 - alpha) / a0, 0.0, 0.0, 0.0, 0.0])
    top = [0.0]

    def step(x):
        total = 0.72 * x
        for p in parts:
            b, a1, a2, x1, x2, y1, y2 = p
            y = b * (x - x2) - a1 * y1 - a2 * y2
            p[3], p[4], p[5], p[6] = x, x1, y, y1
            total += y
        top[0] += 0.7 * (total - top[0])  # the last of the edge
        return top[0]

    return step


def room():
    """A small room with a wooden ceiling: 0.8 seconds, duller as it dies."""
    combs = [[[0.0] * n, 0, 10 ** (-3 * n / RATE / 0.8), 0.0] for n in (653, 743, 829, 907)]
    alls = [[[0.0] * n, 0] for n in (113, 37)]

    def step(x):
        wet = 0.0
        for c in combs:
            line, i, keep, low = c
            y = line[i]
            low += 0.45 * (y - low)
            line[i] = x + keep * low
            c[1] = i + 1 if i + 1 < len(line) else 0
            c[3] = low
            wet += y
        for a in alls:
            line, i = a
            y = line[i]
            v = wet + 0.6 * y
            line[i] = v
            wet = y - 0.6 * v
            a[1] = i + 1 if i + 1 < len(line) else 0
        return x + 0.075 * wet

    return step


def save(name, strings, pipes, seconds, level):
    """Folds what rings past the end onto the start, gives it the body and the room, and
    writes it at `level`, the dB of its mean energy a second as `sim sound` counts it."""
    total = round(seconds * RATE)
    for part in (strings, pipes):
        for i in range(total, len(part)):
            part[i - total] += part[i]
        del part[total:]
    boxed = round_twice(strings, body)
    whole = round_twice([a + b for a, b in zip(boxed, pipes)], room)
    mean = sum(whole) / total
    whole = [x - mean for x in whole]
    size = math.sqrt(sum(x * x for x in whole) / total)
    scale = 10 ** (level / 20) / size
    peak = max(abs(x) for x in whole) * scale
    if peak > 0.95:
        raise SystemExit(f"{name}: a peak of {peak:.2f} at {level} dB: ask for less")
    data = b"".join(struct.pack("<h", round(x * scale * 32767)) for x in whole)
    with wave.open(str(OUT / name), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        f.writeframes(data)
    print(f"{name}: {seconds:.2f} s  peak {peak:.2f}  level {level} dB  {len(data) / 1e6:.1f} MB")


# ---- Playing: from bars to notes ----


class Player:
    """Where each bar begins, a little slower where a phrase ends, and a hand that is
    never quite on the beat. A bar is `beats` long, in the tune's own unit."""

    def __init__(self, bars, beats, unit, slow, seed):
        self.beats = beats
        self.starts, self.units = [], []
        t = 0.0
        for bar in range(bars):
            self.starts.append(t)
            self.units.append(unit * slow.get(bar, 1.0))
            t += beats * self.units[-1]
        self.seconds = t
        self.rng = random.Random(seed)
        room_after = int((t + 5) * RATE)
        self.strings = [0.0] * room_after
        self.pipes = [0.0] * room_after

    def time(self, bar, beat):
        while beat >= self.beats and bar + 1 < len(self.starts):
            bar, beat = bar + 1, beat - self.beats
        return self.starts[bar] + beat * self.units[bar]

    def melody(self, first, bars, level, on="lute", soft=0.45):
        """`bars` is a list of bars, each `D4:1.5 E4:.5 -:1`, `-` a rest. Louder toward
        the middle of a phrase of four bars, and on the first of a bar."""
        for k, bar in enumerate(bars):
            beat = 0.0
            arch = (0.88, 1.0, 1.0, 0.82)[k % 4]
            for word in bar.split():
                name, long = word.split(":")
                long = float(long)
                if name != "-":
                    at = self.time(first + k, beat)
                    held = self.time(first + k, beat + long) - at
                    push = 1.08 if beat == 0 else 0.92 if long < 1 else 1.0
                    loud = level * arch * push * self.rng.uniform(0.94, 1.06)
                    at += 0.02 + self.rng.uniform(-0.008, 0.008)
                    sample = max(0, int(at * RATE))
                    if on == "pipe":
                        pipe(self.pipes, sample, hertz(name), loud, held * 0.93, self.rng)
                    else:
                        # The last of a phrase is left to ring into the rest after it.
                        longer = 0.9 if long * self.units[first + k] > 1.0 else 0.12
                        lute(self.strings, sample, hertz(name), loud, held + longer, soft, self.rng)
                beat += long
            if abs(beat - self.beats) > 1e-6:
                raise SystemExit(f"bar {first + k + 1}, `{bar}`, is {beat} long, not {self.beats}")

    def under(self, first, bars, level):
        """The thumb: a bar is `D3@0 A3@1`, each note rung until the bar ends and a
        little on."""
        for k, bar in enumerate(bars):
            for word in bar.split():
                name, beat = word.split("@")
                beat = float(beat)
                at = self.time(first + k, beat)
                held = self.time(first + k, self.beats) - at + 0.25
                quiet = 1.0 if beat == 0 else 0.6
                loud = level * quiet * self.rng.uniform(0.92, 1.08)
                at += self.rng.uniform(-0.006, 0.006)
                lute(self.strings, max(0, int(at * RATE)), hertz(name), loud, held, 0.75, self.rng)


def day():
    """D dorian, three in a bar, 88 quarters a minute: lute alone. A of eight bars, its
    first four ending open on E, the next closed on D; A again with a climb to the high
    D; B from the fifth above, ending open on C; A once more, plainer, and three bars
    for the strings to die away in."""
    a = [
        "D4:1.5 E4:.5 F4:1", "A4:2 G4:1", "F4:1 G4:.5 F4:.5 E4:1", "E4:2 -:1",
        "F4:1.5 G4:.5 A4:1", "C5:1 B4:.5 A4:.5 G4:1", "E4:1 C4:1.5 B3:.5", "D4:2 -:1",
    ]
    a2 = [
        "D4:1 D4:.5 E4:.5 F4:1", "A4:1.5 B4:.5 G4:1", "F4:.5 G4:.5 A4:.5 F4:.5 E4:1", "E4:2 -:1",
        "F4:1.5 G4:.5 A4:1", "C5:1 D5:1 B4:1", "A4:.5 G4:.5 E4:1 C4:1", "D4:2 -:1",
    ]
    b = [
        "A4:1.5 B4:.5 C5:1", "D5:2 C5:1", "B4:1 A4:.5 G4:.5 A4:1", "A4:2 -:1",
        "C5:1.5 B4:.5 A4:1", "G4:1 F4:.5 G4:.5 E4:1", "F4:1 D4:1 E4:1", "C4:2 -:1",
    ]
    a3 = a[:5] + ["C5:1 B4:.5 A4:.5 G4:.5 F4:.5", "E4:1 C4:1.5 B3:.5", "D4:3"]
    coda = ["-:1 A3:1 C4:1", "D4:3", "-:3"]

    under_a = ["D3@0 A3@1", "D3@0 A3@2", "F3@0 C4@1", "A2@0 E3@1 A3@2",
               "F3@0 C4@1", "C3@0 G3@1", "C3@0 G3@1", "D3@0 A3@1 D3@2"]
    under_a2 = ["D3@0 A3@1 D3@2", "D3@0 A3@1", "F3@0 C4@1", "A2@0 E3@1 A3@2",
                "F3@0 C4@1", "C3@0 G3@1 G3@2", "C3@0 G3@1", "D3@0 A3@1"]
    under_b = ["A2@0 E3@1", "D3@0 A3@1", "G3@0 D4@1", "A2@0 E3@1 A3@2",
               "F3@0 C4@1", "C3@0 G3@1", "D3@0 A3@1", "C3@0 G3@1 C3@2"]
    under_a3 = ["D3@0", "D3@0 A3@2", "F3@0", "A2@0 E3@1",
                "F3@0 C4@1", "C3@0", "C3@0 G3@1", "D3@0 A3@1"]
    under_coda = ["D3@0", "D3@0 A3@1", "-"]

    slow = {7: 1.03, 15: 1.04, 23: 1.06, 30: 1.04, 31: 1.08, 32: 1.08, 33: 1.1}
    p = Player(35, 3, 60 / 88, slow, 1348)
    at = 0
    for tune, thumb, loud in ((a, under_a, 0.92), (a2, under_a2, 1.0), (b, under_b, 1.04), (a3, under_a3, 0.88)):
        p.melody(at, tune, loud)
        p.under(at, thumb, 0.5 * loud)
        at += 8
    p.melody(at, coda, 0.62, soft=0.6)
    p.under(at, [u if u != "-" else "" for u in under_coda], 0.4)
    save("tune_day.wav", p.strings, p.pipes, p.seconds, -24.0)


def town():
    """G mixolydian, six eighths in a bar, a little livelier: the lute has A twice, the
    second time up to the F natural that is the mode's own; a soft pipe has B over the
    lute's open strings; the lute A again with the pipe held long above it, then an end
    for the lute alone."""
    a = [
        "G4:2 A4:1 B4:2 A4:1", "G4:3 D4:3", "G4:2 A4:1 B4:1 C5:1 B4:1", "A4:5 -:1",
        "B4:2 C5:1 D5:2 B4:1", "C5:2 A4:1 F4:3", "G4:2 A4:1 F4:2 E4:1", "G4:5 -:1",
    ]
    a2 = [
        "G4:2 A4:1 B4:1 A4:1 G4:1", "D5:3 B4:3", "C5:2 B4:1 A4:1 B4:1 C5:1", "A4:5 -:1",
        "B4:2 C5:1 D5:2 E5:1", "F5:2 D5:1 C5:3", "B4:2 A4:1 F4:2 E4:1", "G4:5 -:1",
    ]
    b = [
        "D5:3 E5:2 D5:1", "C5:3 A4:3", "B4:2 C5:1 D5:2 C5:1", "B4:5 -:1",
        "C5:3 D5:2 C5:1", "B4:2 A4:1 G4:3", "A4:2 F4:1 G4:2 A4:1", "A4:5 -:1",
    ]
    above = ["D5:6", "B4:5 -:1", "D5:3 E5:3", "D5:5 -:1", "-:6", "-:6", "C5:5 -:1", "D5:5 -:1"]
    coda = ["D4:2 E4:1 F4:2 E4:1", "D4:5 -:1", "B3:2 A3:1 G3:3", "-:6"]

    under_a = ["G2@0 D3@3", "G2@0 G3@3", "G2@0 D3@3", "D3@0 A3@2 D3@4",
               "G2@0 D3@3", "F3@0 C4@3", "C3@0 C3@3", "G2@0 D3@2 G3@4"]
    under_a2 = ["G2@0 D3@3", "G2@0 D3@2 G3@4", "F3@0 F3@3", "D3@0 A3@2 D3@4",
                "G2@0 D3@3", "F3@0 C4@3", "G2@0 C3@3", "G2@0 D3@2 G3@4"]
    under_b = ["G2@0 D3@2 G3@4", "F3@0 C4@2 F3@4", "G2@0 D3@2 G3@4", "G2@0 D3@2 G3@4",
               "C3@0 G3@2 C4@4", "G2@0 D3@2 G3@4", "F3@0 C4@2 F3@4", "D3@0 A3@2 D4@4"]
    under_coda = ["G2@0 D3@3", "G2@0 D3@2 G3@4", "G2@0 D3@3", "G2@0"]

    slow = {7: 1.03, 15: 1.05, 23: 1.06, 31: 1.05, 33: 1.05, 34: 1.08, 35: 1.12}
    p = Player(36, 6, 60 / 58 / 3, slow, 1284)
    p.melody(0, a, 0.92)
    p.under(0, under_a, 0.5)
    p.melody(8, a2, 1.0)
    p.under(8, under_a2, 0.52)
    p.melody(16, b, 0.34, on="pipe")
    p.under(16, under_b, 0.62)
    p.melody(24, a, 0.92)
    p.melody(24, above, 0.17, on="pipe")
    p.under(24, under_a, 0.5)
    p.melody(32, coda, 0.68, soft=0.6)
    p.under(32, under_coda, 0.42)
    save("tune_town.wav", p.strings, p.pipes, p.seconds, -24.0)


if __name__ == "__main__":
    which = sys.argv[1:] or ["day", "town"]
    for name in which:
        {"day": day, "town": town}[name]()
