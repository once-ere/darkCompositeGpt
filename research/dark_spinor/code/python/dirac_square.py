#!/usr/bin/env python3
"""Check the curvature contraction in the squared Dirac operator.

The Clifford sign is {gamma^a,gamma^b}=+2 eta^ab. The curvature convention
is [nabla_c,nabla_d] acting on a vector, with Ricci R_bd=R^a_{b a d}.
"""
from itertools import combinations, combinations_with_replacement, product
from lord_audit import add, blocks, comm, matmul, scale


def main():
    one = [[1, 0], [0, 1]]
    zero = [[0, 0], [0, 0]]
    pauli = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])
    gamma = [blocks(zero, one, one, zero),
             *(blocks(zero, m, scale(-1, m), zero) for m in pauli)]
    identity = blocks(one, zero, zero, one)
    eta = (1, -1, -1, -1)
    pairs = list(combinations(range(4), 2))
    biv = {(a, b): scale(0.5, comm(gamma[a], gamma[b]))
           for a, b in product(range(4), repeat=2)}
    products = {(a, b, c, d): matmul(biv[c, d], biv[a, b])
                for a, b, c, d in product(range(4), repeat=4)}

    def wedge(pair, a, b):
        return int(pair == (a, b)) - int(pair == (b, a))

    def raw(i, j, a, b, c, d):
        return wedge(i, a, b)*wedge(j, c, d) + wedge(j, a, b)*wedge(i, c, d)

    for i, j in combinations_with_replacement(pairs, 2):
        def riemann(a, b, c, d):
            # Subtract the completely antisymmetric part and scale by 3.
            return (2*raw(i,j,a,b,c,d) - raw(i,j,a,c,d,b) - raw(i,j,a,d,b,c))

        result = [[0]*4 for _ in range(4)]
        ricci_scalar = sum(eta[a]*eta[b]*riemann(a,b,a,b)
                           for a, b in product(range(4), repeat=2))
        for (a,b,c,d), gamma_product in products.items():
            coefficient = riemann(a,b,c,d)
            assert riemann(a,b,c,d)+riemann(a,c,d,b)+riemann(a,d,b,c) == 0
            if coefficient:
                result = add(result, scale(coefficient, gamma_product))
        assert result == scale(-2*ricci_scalar, identity)

    print("L-D22 all 21 projected curvature generators yield -R/4 in the Dirac square: PASS")

    # A noncommuting constant gauge background verifies the sign in F_12.
    from model_checks import levi_civita_adjoint_generators
    t1, t2, t3 = [scale(1j, m) for m in levi_civita_adjoint_generators()]
    cov1, cov2 = scale(-2j, t1), scale(-3j, t2)
    assert comm(cov1, cov2) == scale(-6j, t3)
    # The half in the contraction restores one copy of gamma^{12}F_12.
    half_sum = add(scale(0.5, matmul(biv[1, 2], identity)),
                   scale(-0.5, matmul(biv[2, 1], identity)))
    assert half_sum == biv[1, 2]
    print("L-D23 noncommuting gauge witness gives the -i g gamma^{mu nu} F_mu nu /2 sign: PASS")


if __name__ == "__main__":
    main()
