# Check the determinant and archived trial energies of a standing-wave
# pairing state.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/mixed_pair_standing_wave.py results
# Compare stdout with results/mixed_pair_standing_wave_python.txt.
"""Audit the standing-wave transcripts against a direct chain determinant."""
from math import isclose, log
from pathlib import Path
import re
import sys

RESULTS = Path(sys.argv[1]) if len(sys.argv) == 2 else Path(__file__).resolve().parents[2] / "results"


# Eliminate by row pivoting and track the sign of each row swap in the
# determinant.
def determinant(matrix):
    value = 1
    for col in range(len(matrix)):
        row = max(range(col, len(matrix)), key=lambda j: abs(matrix[j][col]))
        if row != col:
            matrix[row], matrix[col] = matrix[col], matrix[row]
            value = -value
        pivot = matrix[col][col]
        value *= pivot
        for row in range(col + 1, len(matrix)):
            scale = matrix[row][col] / pivot
            for j in range(col + 1, len(matrix)):
                matrix[row][j] -= scale * matrix[col][j]
    return value


# Form the determinant of the finite mode chain with the chosen pairing
# harmonics before taking the logarithm.
def logdet(chain, amplitudes):
    harmonics = list(range(-3, 5))
    matrix = [[0j for _ in harmonics] for _ in harmonics]
    for index, n in enumerate(harmonics):
        matrix[index][index] = 0.73 - (-1) ** (n + chain) * (0.17 + n * 0.64) + 0.039j
        if index:
            matrix[index - 1][index] = matrix[index][index - 1] = -amplitudes[(n - 1 + chain) % 2]
    return log(abs(determinant(matrix)))


spot = sum(
    logdet(j, (0.13, 0.13)) - logdet(j, (0.13, 0)) - logdet(j, (0, 0.13)) + logdet(j, (0, 0))
    for j in range(2)
)
# Compare the Rust and Wolfram transcripts for the same spectral test and
# use the retained Rust grid for the coarse-fine energy comparison.
rust = (RESULTS / "mixed_pair_standing_wave_rust.txt").read_text()
wolfram = (RESULTS / "mixed_pair_standing_wave_wolfram.txt").read_text()
for transcript in (rust, wolfram):
    measured = float(re.search(r"determinant_test=[\"]?(-?\d+\.\d+)", transcript)[1])
    assert isclose(measured, spot, abs_tol=1e-12)
spectra = [float(re.search(r"spectral_test=[\"]?(-?\d+\.\d+)", data)[1]) for data in (rust, wolfram)]
assert isclose(*spectra, abs_tol=1e-12)
energies = [float(match) for match in re.findall(r"total=(-?\d+\.\d+)", rust)]
assert len(energies) == 3
assert abs(energies[0] - energies[1]) < 2e-5
assert max(energies) < -0.0026
print(f"DS-B34 direct_determinant={spot:.12f} spectral_disagreement={abs(spectra[0] - spectra[1]):.3g}")
print(f"DS-B35 physical_grid_disagreement={abs(energies[0] - energies[1]):.12f} best_plane_wave=-0.000503074146")
