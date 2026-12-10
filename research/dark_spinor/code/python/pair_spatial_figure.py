#!/usr/bin/env python3
"""Plot the phase speed of the linearized shell across finite cutoff ratios."""
import csv
import sys
from math import hypot, sqrt


def main():
    writer = csv.writer(sys.stdout)
    writer.writerow(("gap_over_wc", "speed_over_vF"))
    for index in range(181):
        x = 10.0 ** (-3.0 + index / 60)
        s = 1.0 / hypot(1.0, x)
        writer.writerow((x, sqrt((1.0 - s * s / 3.0) / 2.0)))


if __name__ == "__main__":
    main()
