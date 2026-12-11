#!/usr/bin/env python3
# Diagonalize the static two-channel exchange in the screened shell model.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/screened_shell.py
# Compare stdout with results/screened_shell_python.txt.
"""Two-channel static Born kernel with an explicit assumed screening mass."""
from math import hypot, isclose, log1p, pi, sinh, sqrt

ALPHA = 0.1
FERMI = 1.0
ZEUGON = 1.0
MASS = 5.0
DENSITY = MASS * FERMI / (2.0 * pi * pi)


# Evaluate the spherical average of a massive propagator at fixed Fermi
# momentum. The mediator mass argument also represents the screening mass in
# the residual channel.
def average(mass):
    return pi * ALPHA / FERMI**2 * log1p(4.0 * FERMI**2 / mass**2)


# Diagonalize the real symmetric two-by-two partial-wave matrix and
# normalize the selected attractive eigenvector before using it in the gap
# estimate.
def eigenchannel(screening):
    diagonal = average(screening)
    off_diagonal = sqrt(2.0) * average(ZEUGON)
    discriminant = hypot(diagonal, 2 * off_diagonal)
    upper = (diagonal + discriminant) / 2.0
    lower = -(off_diagonal**2) / upper
    neutral = off_diagonal / upper
    ratio = hypot(1.0, neutral)
    return diagonal, off_diagonal, upper, lower, neutral / ratio, 1.0 / ratio


def main():
    diagonal, off, upper, lower, neutral, charged = eigenchannel(0.5)
    assert isclose(diagonal * charged + off * neutral, upper * charged)
    assert isclose(off * charged, upper * neutral)
    assert isclose(upper + lower, diagonal)
    assert upper > 0 > lower
    singlet_strength = 2 * sqrt(2.0) * off / 3
    assert isclose(singlet_strength, 4 * pi * ALPHA / 3 * log1p(4))
    print("DS-B13 screened static exchange has one attractive and one repulsive eigenchannel: PASS")

    gap = 1.0 / sinh(1.0 / (DENSITY * upper))
    assert isclose(singlet_strength, 0.674159776281582)
    assert eigenchannel(0.125)[2] > eigenchannel(0.5)[2] > eigenchannel(2.0)[2]
    assert eigenchannel(0.125)[4] < neutral < eigenchannel(2.0)[4]
    print("DS-B14 conditional largest-channel gap and screening sensitivity: PASS")
    print(f"G+={upper:.12f}; G-={lower:.12f}; weight_P={charged**2:.12f}; "
          f"lambda+={DENSITY * upper:.12f}; gap/wc={gap:.12f}")


if __name__ == "__main__":
    main()
