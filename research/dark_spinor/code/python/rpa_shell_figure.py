#!/usr/bin/env python3
# Tabulate screened exchange for finite and long-wavelength polarization.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/rpa_shell_figure.py
# Compare stdout with figures/rpa_screening_curve.csv.
"""Sample the normal-state electrostatic propagator used in the shell match."""
import csv
import sys

from rpa_shell import lindhard, normal_screening_mass_squared
from screened_shell import FERMI, ZEUGON


def main():
    # Use transfer in units of twice the Fermi momentum. Maintain the same
    # numerator and screening scale in both denominator prescriptions.
    writer = csv.writer(sys.stdout)
    writer.writerow(("q_over_2kF", "rpa", "long_wave"))
    mass_squared = normal_screening_mass_squared()
    for index in range(201):
        t = index / 200
        q_squared = (2 * FERMI * t) ** 2
        numerator = ZEUGON**2
        writer.writerow((t, numerator / (q_squared + mass_squared * lindhard(t)),
                         numerator / (q_squared + mass_squared)))


if __name__ == "__main__":
    main()
