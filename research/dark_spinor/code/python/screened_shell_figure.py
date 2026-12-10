#!/usr/bin/env python3
"""Sample the screened shell response along a prescribed screening-mass range."""
import csv
import sys
from math import sinh

from screened_shell import DENSITY, eigenchannel


def main():
    writer = csv.writer(sys.stdout)
    writer.writerow(("screening_over_mZ", "gap_over_wc", "charged_weight"))
    for index in range(101):
        screening = 2.0 ** (-3 + 4 * index / 100)
        _, _, attraction, _, _, charged = eigenchannel(screening)
        writer.writerow((screening, 1 / sinh(1 / (DENSITY * attraction)), charged**2))


if __name__ == "__main__":
    main()
