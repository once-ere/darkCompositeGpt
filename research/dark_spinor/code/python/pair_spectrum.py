#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/pair_spectrum.py
# Run with --csv to reproduce figures/pair_retarded_kernel.csv.
# Compare stdout with results/pair_spectrum_python.txt.
"""Homogeneous retarded pair kernels below the two-quasiparticle threshold."""
import argparse
import csv
from math import atan, hypot, isclose, log, pi, sinh, sqrt
import sys


# Below the two-particle threshold, write both real-frequency kernels using
# the same arctangent. Their threshold behavior differs because the factors
# of sqrt(1-u^2) occur on opposite sides of the quotient.
def kernel(u, s):
    if u == 0:
        return 2 * s, 0.0
    root = sqrt((1 - u) * (1 + u))
    common = 2 * atan(s * u / root)
    return common * root / u, -common * u / root


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", action="store_true", help="write normalized kernel plot data")
    args = parser.parse_args()
    lam = 5 / (2 * pi ** 2) * (4 * pi / 30) * log(5)
    x = 1 / sinh(1 / lam)
    s = 1 / hypot(1, x)
    # The plot mode tabulates points below threshold and includes the
    # separately evaluated zero-frequency endpoint.
    if args.csv:
        writer = csv.writer(sys.stdout)
        writer.writerow(("omega_over_2gap", "radial_over_N0", "phase_over_N0"))
        for i in range(400):
            u = i / 400
            writer.writerow((u, *kernel(u, s)))
        return

    radial0, phase0 = kernel(0, s)
    assert radial0 == 2 * s and phase0 == 0
    for u in (0.25, 0.5, 0.75, 0.9):
        radial, phase = kernel(u, s)
        assert radial > 0 and phase < 0
        assert isclose(radial / phase, -(1 - u * u) / (u * u), rel_tol=1e-14)
    print("DS-B11 closed real-frequency radial and phase kernel signs: PASS")
    # Check the threshold scaled limits on the approach from below.
    u = 1 - 1e-10
    root = sqrt((1 - u) * (1 + u))
    radial, phase = kernel(u, s)
    assert isclose(radial / root, pi, rel_tol=2e-5)
    assert isclose(phase * root, -pi, rel_tol=2e-5)
    print("DS-B12 static phase zero and square-root threshold coefficients: PASS")
    print(f"Normalized single quasiparticle threshold d/wc={x:.12f}; 2d/wc={2*x:.12f}")


if __name__ == "__main__":
    main()
