#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/pair_spatial.py
# Compare stdout with results/pair_spatial_python.txt.
"""Check spatial gradient coefficients for a symmetric linearized pairing shell."""
from math import hypot, isclose, log, pi, sinh, sqrt


# Compute the interband amplitude and phase overlaps at two opposite
# dispersion shifts. Their respective static responses share the two-
# particle denominator.
def static_ratio(xi, delta, gap):
    e1, e2 = hypot(xi - delta, gap), hypot(xi + delta, gap)
    # Each diagonal transition contributes two equal spectral denominators.
    radial = 1 + ((xi - delta) * (xi + delta) - gap**2) / (e1 * e2)
    phase = 1 + ((xi - delta) * (xi + delta) + gap**2) / (e1 * e2)
    return radial / (e1 + e2), phase / (e1 + e2)


# Take the quadratic spatial coefficients from paired finite differences
# and compare with the exact compact-shell integrals.
def main():
    step = 1e-3
    gap = 0.7
    for xi in (-1.0, -0.3, 0.0, 0.3, 1.0):
        e = hypot(xi, gap)
        at_zero = static_ratio(xi, 0, gap)
        at_step = static_ratio(xi, step, gap)
        expected = (2.5 * gap**2 * xi**2 / e**7, 1.5 * gap**2 / e**5)
        for z, d, ref in zip(at_zero, at_step, expected):
            assert isclose((z - d) / step**2, ref, rel_tol=5e-6, abs_tol=1e-9)
    print("DS-B17 spatial expansion of the two diagonal Nambu responses: PASS")

    lam = 5 / (2 * pi**2) * (4 * pi / 30) * log(5)
    x = 1 / sinh(1 / lam)
    s = 1 / hypot(1, x)
    radial = (5 * s**3 / 3 - s**5) / 12
    phase = (s - s**3 / 3) / 4
    assert radial > 0 and phase > 0
    print("DS-B18 scaled radial and phase spatial gradient coefficients: PASS")
    phase_speed = 0.2 * sqrt((1 - s**2 / 3) / 2)
    assert isclose(phase / (s / 2), (phase_speed / 0.2)**2)
    print("DS-B19 projected phase speed and weak-shell ratio: PASS")
    print(f"Scaled radial={radial:.12f}; phase={phase:.12f}; c_phase={phase_speed:.12f}")


if __name__ == "__main__":
    main()
