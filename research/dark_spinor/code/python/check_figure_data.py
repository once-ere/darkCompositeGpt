#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/check_figure_data.py figures
# Compare stdout with results/figures_python.txt.
"""Cross-check the Wolfram figure tables with standard-library arithmetic."""
import csv
import math
import sys
from pathlib import Path


# Check the exact column names before converting entries, then require
# every row to be finite and have the declared length.
def table(folder, name, columns):
    with (folder / name).open(newline="") as stream:
        rows = csv.reader(stream)
        assert next(rows) == columns, name
        data = [tuple(map(float, row)) for row in rows]
    assert all(len(row) == len(columns) and all(map(math.isfinite, row))
               for row in data), name
    return data


def close(expected, observed):
    assert math.isclose(expected, observed, rel_tol=2e-12, abs_tol=2e-14), (expected, observed)


def main(folder):
    gap = table(folder, "bcs_gap_curve.csv", ["lambda", "gap_ratio"])
    energy = table(folder, "bcs_potential.csv", ["gap_ratio", "omega_ratio"])
    [(lam, x_min, y_min)] = table(
        folder, "bcs_benchmark_point.csv", ["lambda", "gap_ratio", "omega_ratio"])
    assert len(gap) == 191 and len(energy) == 162
    # Recompute the gap from its coupling for every sample. Also check that
    # the stationary benchmark is included at the exact marked location.
    for index, (x, y) in enumerate(gap, start=10):
        close(index / 200, x)
        close(1 / math.sinh(1 / x), y)
    assert [x for x, _ in energy] == sorted({x for x, _ in energy})
    close(0, energy[0][0])
    close(0.8, energy[-1][0])
    close(0.5, lam)
    close(1 / math.sinh(1 / lam), x_min)
    for x, y in energy:
        # Stable evaluation near zero: sqrt(1+x^2)-1=x^2/(sqrt(1+x^2)+1).
        integral = x*x/(math.hypot(1, x)+1) + (x*x*math.asinh(1/x) if x else 0)
        close(x*x/lam - integral, y)
    energy_at_min = min(energy, key=lambda row: row[1])
    close(x_min, energy_at_min[0])
    close(y_min, energy_at_min[1])
    close(-0.037314720727548, y_min)
    print("DS-F01 all 191 dimensionless gap samples match the independent formula: PASS")
    print("DS-F02 all 162 potential samples and the marked stationary point agree: PASS")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
