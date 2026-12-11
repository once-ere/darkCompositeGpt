#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/spinor_stress_checks.py
# Compare stdout with results/spinor_stress_checks_python.txt.
"""Verify the spin connection drops out of the symmetric tetrad variation."""
from itertools import combinations_with_replacement, product
from lord_audit import add, blocks, comm, matmul, scale


# Vary the symmetric part of the coframe and form the induced linear spin
# connection in a flat orthonormal frame.
def main():
    one = [[1, 0], [0, 1]]
    zero2 = [[0, 0], [0, 0]]
    zero4 = [[0]*4 for _ in range(4)]
    pauli = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])
    gamma = [blocks(zero2, one, one, zero2),
             *(blocks(zero2, m, scale(-1, m), zero2) for m in pauli)]
    idx = range(4)
    anticommutators = {}
    for c, a, b in product(idx, repeat=3):
        biv = scale(0.5, comm(gamma[a], gamma[b]))
        anticommutators[(c,a,b)] = add(matmul(gamma[c], biv),matmul(biv, gamma[c]))
    for i, j in combinations_with_replacement(idx, 2):
        for direction in idx:
            # An elementary perturbation in the derivative of symmetric s_ab.
            def ds(k, a, c):
                return int(k == direction and tuple(sorted((a,c))) == (i,j))

            total = zero4
            for c,a,b in product(idx, repeat=3):
                delta_omega = ds(b,a,c)-ds(a,b,c)
                if delta_omega:
                    total = add(total, scale(delta_omega, anticommutators[(c,a,b)]))
            assert total == zero4
    # The varied spin connection multiplies the Clifford insertion tested
    # above. The contraction is zero for the symmetric perturbation.
    print("L-D27 symmetric coframe variation cancels the spin-connection insertion: PASS")


if __name__ == "__main__":
    main()
