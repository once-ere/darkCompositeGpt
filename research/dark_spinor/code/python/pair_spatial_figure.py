#!/usr/bin/env python3
# Sample the pairing phase-mode speed relative to the Fermi velocity.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/pair_spatial_figure.py
# Compare stdout with figures/pair_phase_speed.csv.
"""Plot the phase speed of the linearized shell across finite cutoff ratios."""
import csv
import sys
from math import hypot, sqrt


def main():
    # Write the dimensionless gap-to-cutoff ratio and speed to standard
    # output as a two-column CSV.
    writer = csv.writer(sys.stdout)
    writer.writerow(("gap_over_wc", "speed_over_vF"))
    for index in range(181):
        x = 10.0 ** (-3.0 + index / 60)
        s = 1.0 / hypot(1.0, x)
        writer.writerow((x, sqrt((1.0 - s * s / 3.0) / 2.0)))


if __name__ == "__main__":
    main()
