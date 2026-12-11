#!/usr/bin/env python3
# Check the homogeneous rotating complex scalar equation of state.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/rotating_fluid.py
# Compare stdout with results/rotating_fluid_python.txt.
# Pass --csv to regenerate figures/rotating_fluid_eos.csv.
"""Adiabatic canonical scalar equation of state on the rotating branch."""
import argparse
import csv
from fractions import Fraction
from math import isclose, sqrt
import sys


# The dimensionless quartic-to-quadratic contribution y determines the
# pressure-to-density ratio and the adiabatic sound speed.
def eos(y):
    return y / (2 + 3 * y), y / (1 + 3 * y)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", action="store_true", help="sample equation of state for the plot")
    args = parser.parse_args()
    # The plotting mode emits the same algebraic formulas on a logarithmic
    # sampling grid.
    if args.csv:
        writer = csv.writer(sys.stdout)
        writer.writerow(("quartic_ratio", "w", "sound_speed_squared"))
        for i in range(201):
            y = 10 ** (-4 + 7 * i / 200)
            writer.writerow((y, *eos(y)))
        return

    for r in (Fraction(1, 10), Fraction(1), Fraction(10)):
        mass_squared, coupling = 7, 3
        mu_squared = mass_squared + 2 * coupling * r
        potential = mass_squared * r + coupling * r**2
        rho = r * mu_squared + potential
        pressure = r * mu_squared - potential
        assert rho == 2 * mass_squared * r + 3 * coupling * r**2
        assert pressure == coupling * r**2
        assert rho + pressure == 2 * r * mu_squared
        assert rho + 3 * pressure > 0
        y = coupling * r / mass_squared
        assert eos(y)[0] == pressure / rho
        assert eos(y)[1] == 2 * coupling * r / (2 * mass_squared + 6 * coupling * r)

        def values(radius_squared):
            mu = sqrt(mass_squared + 2 * coupling * radius_squared)
            return 2 * radius_squared * mu, 2 * mass_squared * radius_squared + 3 * coupling * radius_squared**2

        x = float(r)
        delta = x * 1e-5
        n_plus, rho_plus = values(x + delta)
        n_minus, rho_minus = values(x - delta)
        assert isclose((rho_plus - rho_minus) / (n_plus - n_minus), sqrt(mu_squared), rel_tol=1e-9)
    print("DS-B22 rotating canonical source and enthalpy identity: PASS")
    assert eos(0) == (0, 0)
    assert all(0 < v < 1/3 for v in eos(1e5))
    print("DS-B23 repulsive quartic branch has positive pressure and bounded sound speed: PASS")
    print("At y=1: w=0.2, c_s^2=0.25")


if __name__ == "__main__":
    main()
