# Collect finite-cutoff and infinite-domain response data into one figure
# table.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/continuum_bcs_response_curve.py results "$output"
# Set output to a new CSV path. Compare it with figures/continuum_bcs_response_curve.csv.
"""Build the cutoff figure table from the stored Rust and Wolfram outputs."""
import csv
from pathlib import Path
import re
import sys


def main():
    results, output = map(Path, sys.argv[1:])
    # Select one transfer and frequency and the finest retained common
    # radial panel count. These rows supply the positive inverse-cutoff
    # points.
    with (results / "continuum_bcs_response_results.csv").open() as stream:
        selected = [
            row for row in csv.DictReader(stream)
            if (row["q"], row["omega"], row["radial_panels"]) == ("0.8", "0.6", "1024")
            and row["cutoff"] != "infinite"
        ]
    wolfram = (results / "continuum_bcs_response_wolfram.txt").read_text()

    def field(label):
        return re.search(re.escape(label) + r'="([\d.]+)', wolfram).group(1)

    # Use the independent Wolfram infinite-domain result at inverse cutoff
    # zero, followed by the sorted finite-radius points.
    rows = [(0.0, field("DS-B65 gap"), field(" pi"), field(" D"))]
    rows += sorted(
        (1 / float(row["cutoff"]), row["gap"], row["conserving_pi"], row["screened"])
        for row in selected
    )
    with output.open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(("inverse_cutoff", "gap", "pi_ext", "D"))
        writer.writerows(rows)


if __name__ == "__main__":
    main()
