# Independently integrate retarded density response from the stored
# discretized gap.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/mixed_pair_retarded_ward.py figures/mixed_pair_off_shell_curve.csv
# Compare stdout with results/mixed_pair_retarded_ward_python.txt.
"""Independently integrate the retarded paired density from archived gap data."""
from bisect import bisect_left
from cmath import phase
import csv
import math
from pathlib import Path
import sys


def gauss_legendre(n):
    """Return nodes and weights on [-1, 1] from the Legendre recursion."""
    for k in range(n):
        x = math.cos(math.pi * (k + 0.75) / (n + 0.5))
        while True:
            previous, polynomial = 1.0, x
            for i in range(2, n + 1):
                previous, polynomial = polynomial, ((2 * i - 1) * x * polynomial - (i - 1) * previous) / i
            derivative = n * (previous - x * polynomial) / (1.0 - x * x)
            change = polynomial / derivative
            x -= change
            if abs(change) < 2e-15:
                yield x, 2.0 / ((1.0 - x * x) * derivative * derivative)
                break


def integrate(path):
    with path.open(newline="") as stream:
        profile = [(float(r["xi"]), float(r["paired"])) for r in csv.DictReader(stream)]
    xs, gaps = zip(*profile)

    # Interpolate between adjacent dispersion grid points and use the
    # nearest stored value beyond the tabulated ends.
    def gap(x):
        upper = bisect_left(xs, x)
        if upper == 0:
            return gaps[0]
        if upper == len(xs):
            return gaps[-1]
        lower = upper - 1
        return gaps[lower] + (gaps[upper] - gaps[lower]) * (x - xs[lower]) / (xs[upper] - xs[lower])

    # Use the mean of the two central gap nodes to set the dimensionless
    # probe scale. The hyperbolic change of variable resolves the small
    # energy region.
    gap_f = (gaps[47] + gaps[48]) / 2.0
    span = math.asinh(0.02 / gap_f)
    probes = [0, 1.25 + 0.03j, 2.4 + 0.03j]
    squared = [(probe * gap_f) ** 2 for probe in probes]
    results = [0j] * len(probes)
    angles = list(gauss_legendre(160))
    for node, weight in gauss_legendre(1200):
        u = span * node
        center = gap_f * math.sinh(u)
        measure = gap_f * math.cosh(u) * span * weight
        for cosine, angular in angles:
            offset = 0.375 * gap_f * cosine
            upper, lower = center + offset, center - offset
            p = complex(upper, gap(upper))
            m = complex(lower, gap(lower))
            # The angle of each complex dispersion-gap pair is its particle-
            # hole mixing angle. Their difference gives the interband
            # overlap.
            overlap = math.sin((phase(p) - phase(m)) / 2.0) ** 2
            energy = abs(p) + abs(m)
            numerator = 0.5 * angular * measure * overlap * energy
            for i, z2 in enumerate(squared):
                results[i] += numerator / (energy * energy - z2)
    return results


if __name__ == "__main__":
    actual = integrate(Path(sys.argv[1]))
    expected = [0.029306303252, 0.041723485423 + 0.000877273914j,
                -0.055590015587 + 0.080448831748j]
    error = max(abs(a - b) for a, b in zip(actual, expected))
    if error > 2e-6:
        raise ValueError(f"Density quadrature difference is {error:.4e}")
    print(f"DS-B51 static={actual[0].real:.12f} low={actual[1]} high={actual[2]} max_delta={error:.6e}")
