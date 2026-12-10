#!/usr/bin/env python3
"""Exact second-language counterparts for the auxiliary trace and volume checks."""
from itertools import product, combinations
from lord_audit import add, blocks, comm, matmul, scale, trace


def main():
    ident = [[1, 0], [0, 1]]
    zero = [[0, 0], [0, 0]]
    pauli = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])
    g = [blocks(zero, ident, ident, zero),
         *(blocks(zero, m, scale(-1, m), zero) for m in pauli)]
    sign = (1, -1, -1, -1)
    low = [scale(s, m) for s, m in zip(sign, g)]
    # g_L=1 keeps all values integers or half-integers.
    for i, j in combinations(range(4), 2):
        rate = scale(0.25, comm(g[i], g[j]))
        rebuilt = [[0]*4 for _ in range(4)]
        for b, e in product(range(4), repeat=2):
            bivector_down = scale(0.5, comm(low[b], low[e]))
            bivector_up = scale(0.5, comm(g[b], g[e]))
            normalization = trace(matmul(bivector_down, rate))
            shift = -normalization/4
            rebuilt = add(rebuilt, scale(0.5*shift, bivector_up))
            derivative = trace(matmul(comm(rate, low[b]), g[e]))/4
            assert derivative == normalization*sign[e]/2
            assert derivative + 2*shift*sign[e] == 0
            if (b, e) == (i, j):
                assert normalization and normalization == -4*shift
        assert rebuilt == rate
    print("L-D17 ordinary trace extracts and reconstructs all local bivector shifts: PASS")
    print("L-D18 derivative trace and corrected auxiliary shifts cancel exactly: PASS")

    def volume(*v):
        if len(set(v)) != 4:
            return 0
        return (-1)**sum(left > right for k, left in enumerate(v) for right in v[k+1:])

    # Check the volume insertion for every matrix unit and every component.
    for i, j in product(range(4), repeat=2):
        for args in product(range(4), repeat=4):
            inserted = sum(volume(*args[:k], j, *args[k+1:]) for k in range(4) if args[k] == i)
            assert inserted == (i == j)*volume(*args)
    print("L-D19 covariant volume uses minus the connection insertion, whose trace form is verified: PASS")


if __name__ == "__main__":
    main()
