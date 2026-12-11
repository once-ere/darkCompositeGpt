#!/usr/bin/env python3
# Tabulate the conditional shell gap and charged-channel weight versus
# screening.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/screened_shell_figure.py
# Compare stdout with figures/screened_shell_curve.csv.
"""Sample the screened shell response along a prescribed screening-mass range."""
import csv
import sys
from math import sinh

from screened_shell import DENSITY, eigenchannel


def main():
    # Each row recomputes the attractive eigenvalue and normalized charged-
    # state amplitude. Squaring the amplitude yields its probability weight.
    writer = csv.writer(sys.stdout)
    writer.writerow(("screening_over_mZ", "gap_over_wc", "charged_weight"))
    for index in range(101):
        screening = 2.0 ** (-3 + 4 * index / 100)
        _, _, attraction, _, _, charged = eigenchannel(screening)
        writer.writerow((screening, 1 / sinh(1 / (DENSITY * attraction)), charged**2))


if __name__ == "__main__":
    main()
