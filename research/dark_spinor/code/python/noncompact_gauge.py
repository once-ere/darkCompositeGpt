#!/usr/bin/env python3
"""Check explicit noncompact adjoint and kinetic-sign witnesses."""
from lord_audit import add, comm, matmul, scale, sub, trace
from model_checks import transpose

ZERO = [[0 for _ in range(4)] for _ in range(4)]


def unit(a, b):
    return [[int((i, j) == (a, b)) for j in range(4)] for i in range(4)]


def adjoint(matrix):
    return [[entry.conjugate() for entry in row] for row in transpose(matrix)]


def main():
    h = add(add(unit(0, 0), unit(1, 1)), scale(-1, add(unit(2, 2), unit(3, 3))))
    x = add(unit(0, 2), unit(2, 0))
    y = scale(1j, sub(unit(0, 0), unit(2, 2)))
    z = scale(1j, sub(unit(0, 2), unit(2, 0)))

    for generator in (x, y, z):
        assert trace(generator) == 0
        assert add(matmul(adjoint(generator), h), matmul(h, generator)) == ZERO
    positive_rate = sub(y, z)
    negative_rate = add(y, z)
    assert positive_rate != ZERO and negative_rate != ZERO
    assert comm(x, positive_rate) == scale(2, positive_rate)
    assert comm(x, negative_rate) == scale(-2, negative_rate)
    print("DS-G15 real nonzero adjoint eigenvalues force null directions of invariant forms: PASS")

    def norm(generator):
        return -trace(matmul(generator, generator)).real

    # For electric and magnetic magnitudes 1 and 2, the quadratic energy is
    # 5/2 times the kinetic norm of the single internal generator.
    assert norm(x) == -2 and norm(y) == 2
    assert (5 * norm(x) / 2, 5 * norm(y) / 2) == (-5, 5)
    print("DS-G16 fundamental trace form and quadratic energies have both signs: PASS")


if __name__ == "__main__":
    main()
