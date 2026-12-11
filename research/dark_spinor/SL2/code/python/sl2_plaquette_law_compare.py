"""Compare independently computed finite and limiting CDFs (DS-G97j)."""

from pathlib import Path
import sys


def probabilities(path):
    """Index probabilities by the regulator and the CDF's evaluation point."""
    rows = {}
    for line in Path(path).read_text().splitlines():
        record = line.strip('"')
        if record and record[0].isdigit():
            numbers = tuple(map(float, record.split(",")))
            # The fixed path has two independent inputs and the joint path
            # has three. Tuple length keeps the paths distinct.
            rows[numbers[:-2]] = numbers[-2:]
    return rows


rust, wolfram = map(probabilities, sys.argv[1:])
if len(wolfram) != 24 or not wolfram.keys() <= rust.keys():
    raise SystemExit("Expected 24 common probability rows.")
largest_error = max(
    abs(a - b)
    for key, analytic in wolfram.items()
    for a, b in zip(analytic, rust[key])
)
if largest_error >= 2e-9:
    raise SystemExit(f"Probability difference exceeds tolerance: {largest_error:.3g}")
print(f"{len(wolfram)} common CDF rows; largest absolute difference {largest_error:.3g}")
