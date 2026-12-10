#!/usr/bin/env python3
"""Exact witnesses for the frame derivation rules and frame Jacobi equation."""
from fractions import Fraction
from itertools import product
from lord_audit import add, matmul, scale, sub

I = range(4)


def leibniz():
    def matrix_a(x):
        return [[1 + x[0] + x[3], x[2]], [x[1] - 1, 2 - x[0]]]

    def matrix_b(x):
        return [[x[1], 1 + x[0]], [1 - x[3], 2 + x[2]]]

    def directional(f, a):
        x_plus = tuple(int(k == a) for k in I)
        x_minus = tuple(-v for v in x_plus)
        # All evaluated matrix entries are quadratic or lower at the origin.
        return scale(Fraction(a + 1, 2), sub(f(x_plus), f(x_minus)))

    origin = (0, 0, 0, 0)
    const = [[2, 3], [5, 7]]
    for a in I:
        lhs = directional(lambda x: matmul(matrix_a(x), matrix_b(x)), a)
        rhs = add(matmul(directional(matrix_a, a), matrix_b(origin)),
                  matmul(matrix_a(origin), directional(matrix_b, a)))
        assert lhs == rhs
        assert directional(lambda _: const, a) == [[0, 0], [0, 0]]
    assert matmul(matrix_a(origin), matrix_b(origin)) != matmul(matrix_b(origin), matrix_a(origin))
    print("L-D39 frame derivations preserve the order in matrix Leibniz and kill constants: PASS")


def frame_jacobi():
    # Diagonal directions d_a=f_a partial_a and f_a=a+1+x_(a-1) for a>0.
    origin = (0, 0, 0, 0)

    def f(a, point):
        return Fraction(a + 1 + (point[a - 1] if a else 0))

    def df(a, b):
        return int(a > 0 and b == a - 1)

    def coefficient(a, b, c):
        return (f(a, origin) * df(b, a) / f(b, origin) * (b == c)
                - f(b, origin) * df(a, b) / f(a, origin) * (a == c))

    def derivative(a, b, c, out):
        def directional_ratio(i, j):
            return f(a, origin) * (
                df(i, a) / f(j, origin)
                - f(i, origin) * df(j, a) / f(j, origin)**2
            )
        return (directional_ratio(b, c) * df(c, b) * (c == out)
                - directional_ratio(c, b) * df(b, c) * (b == out))

    nonzero = False
    for a, b, c, out in product(I, repeat=4):
        cyc = ((a, b, c), (b, c, a), (c, a, b))
        slopes = sum(derivative(i, j, k, out) for i, j, k in cyc)
        products = sum(coefficient(j, k, e) * coefficient(i, e, out)
                       for i, j, k in cyc for e in I)
        assert slopes + products == 0
        nonzero |= slopes != 0
    assert nonzero
    print("L-D40 derivative and product terms cancel in frame Jacobi (4-7a): PASS")


if __name__ == "__main__":
    leibniz()
    frame_jacobi()
