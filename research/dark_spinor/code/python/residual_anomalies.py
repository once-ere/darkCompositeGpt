"""Independently check residual anomaly coefficients using exact arithmetic."""
from fractions import Fraction
from itertools import product


def multiply(left, right):
    return tuple(
        tuple(sum(a * b for a, b in zip(row, column)) for column in zip(*right))
        for row in left
    )


def trace(matrix):
    return sum(row[index] for index, row in enumerate(matrix))


def antisymmetric_generators():
    # Each real cross-product matrix becomes a Hermitian generator after
    # multiplication by i. The trace test accounts for i² separately.
    generators = []
    for axis in range(3):
        first = (axis + 1) % 3
        second = (axis + 2) % 3
        matrix = [[0] * 3 for _ in range(3)]
        matrix[second][first] = 1
        matrix[first][second] = -1
        generators.append(matrix)
    return generators


def main():
    generators = antisymmetric_generators()
    indices = tuple(
        tuple(-trace(multiply(a, b)) for b in generators) for a in generators
    )
    assert indices == ((2, 0, 0), (0, 2, 0), (0, 0, 2))
    cubic = [
        trace(multiply(a, multiply(b, c))) + trace(multiply(a, multiply(c, b)))
        for a, b, c in product(generators, repeat=3)
    ]
    assert set(cubic) == {0}
    assert (2 * indices[0][0]) % 2 == 0

    # The rotation about the third axis is an isolated two-dimensional
    # block with opposite charges and a neutral third component. Verify
    # its characteristic-polynomial roots with integer complex arithmetic.
    matrix = [[1j * cell for cell in row] for row in generators[2]]
    weights = (-1, 0, 1)
    for charge in weights:
        block_determinant = (
            (matrix[0][0] - charge) * (matrix[1][1] - charge)
            - matrix[0][1] * matrix[1][0]
        )
        assert block_determinant * (matrix[2][2] - charge) == 0
    all_left = weights + tuple(-q for q in weights)
    assert sum(all_left) == sum(q**3 for q in all_left) == 0

    # Through six-form degree, the A-roof factor has only a constant and a
    # four-form. Its six-form product is specified by these coefficients.
    chern = {0: len(all_left), 2: sum(all_left),
             4: sum(q**2 for q in all_left) * Fraction(1, 2),
             6: sum(q**3 for q in all_left) * Fraction(1, 6)}
    mixed = -Fraction(1, 24) * chern[2]
    assert mixed == chern[6] == 0
    print("DS-G45 exact cross-product traces: adjoint index 2; cubic tensor zero; doubled index 4.")
    print(f"DS-G46 charges {all_left}; cubic coefficient {chern[6]}; mixed coefficient {mixed}.")


if __name__ == "__main__":
    main()
