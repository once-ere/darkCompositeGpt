"""Check the compact adjoint commutant using exact row elimination."""
from fractions import Fraction
from itertools import product


def commutator_rows():
    # Work with real infinitesimal rotations about xy, yz and zx planes.
    # Multiplication by i changes none of their commutant equations.
    for first, second in ((0, 1), (1, 2), (2, 0)):
        rotation = [[0] * 3 for _ in range(3)]
        rotation[first][second] = -1
        rotation[second][first] = 1
        for row, col in product(range(3), repeat=2):
            coefficients = [0] * 9
            for i in range(3):
                coefficients[3 * i + col] += rotation[row][i]
                coefficients[3 * row + i] -= rotation[i][col]
            yield [Fraction(entry) for entry in coefficients]


def row_rank(rows):
    pivots = {}
    for row in rows:
        for index in range(len(row)):
            value = row[index]
            if not value:
                continue
            if index not in pivots:
                pivots[index] = [cell / value for cell in row]
                break
            row = [a - value * b for a, b in zip(row, pivots[index])]
    return len(pivots)


if __name__ == "__main__":
    rows = list(commutator_rows())
    identity = (1, 0, 0, 0, 1, 0, 0, 0, 1)
    assert row_rank(rows) == 8
    assert all(sum(a * b for a, b in zip(row, identity)) == 0 for row in rows)
    print("DS-G52 rational row rank 8; the identity spans the nullspace.")

    # For S=J=0 the triangle condition is 0 <= L <= 0. Use both possible
    # ordinary intrinsic-parity signs for two copies of the same particle.
    min_ell, max_ell = 0, 0
    allowed_parities = {
        intrinsic**2 * (-1)**ell
        for intrinsic in (-1, 1)
        for ell in range(min_ell, max_ell + 1)
    }
    assert allowed_parities == {1}
    print("DS-G53 allowed pair parity +1 for each ordinary intrinsic-parity choice.")
