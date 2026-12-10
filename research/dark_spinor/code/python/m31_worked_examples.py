#!/usr/bin/env python3
"""Exact octonion, Lorentz super-loop and isospin examples."""
from itertools import combinations, product

from lord_audit import add, blocks, matmul, scale
from lord_bw_jets import rank
from lord_spin_curvature import gamma_matrices
from model_checks import transpose
from noncompact_gauge import adjoint

TRIPLES = [(1,2,3),(1,4,5),(2,4,6),(3,4,7),(1,7,6),(2,5,7),(3,6,5)]
I2 = [[1,0],[0,1]]
ZERO2 = [[0,0],[0,0]]
PAULI = [[[0,1],[1,0]], [[0,-1j],[1j,0]], [[1,0],[0,-1]]]


def table():
    out = {(0,j):(1,j) for j in range(8)}
    out.update({(j,0):(1,j) for j in range(8)})
    out.update({(j,j):(-1,0) for j in range(1,8)})
    for a,b,c in TRIPLES:
        for i,j,k in ((a,b,c),(b,c,a),(c,a,b)):
            out[i,j] = (1,k)
            out[j,i] = (-1,k)
    return out


def loop_examples():
    multiplication = table()

    def mul(x,y):
        sign, i = multiplication[x[1],y[1]]
        return (x[0]*y[0]*sign,i)

    e = [(1,k) for k in range(8)]
    assert mul(mul(e[1],e[2]),e[4]) == e[7]
    assert mul(e[1],mul(e[2],e[4])) == (-1,7)
    for x,y,z in product(e, repeat=3):
        assert mul(mul(z,x),mul(y,z)) == mul(mul(z,mul(x,y)),z)
    # A point in the complex loop, with nonzero complex coefficient.
    # (5/4, 3 i/4 e_4) has algebraic norm 25/16-9/16=1.
    assert 5**2 - 3**2 == 4**2
    print("DS-G22 explicit nonassociativity, Moufang identity on unit basis, and complex unit-norm example: PASS")


def spinor_example():
    eps = scale(1j, PAULI[1])
    quat = [I2, *(scale(-1j, s) for s in PAULI)]

    def encode(b):
        return matmul(scale(-1,eps),transpose(b))

    images = [encode(b) for b in quat]
    images += [scale(1j,z) for z in images]
    columns = [tuple(int(x) for row in z for w in row for x in (w.real,w.imag)) for z in images]
    assert rank(columns) == 8
    assert images[0] == [[0,-1],[1,0]]
    assert images[2] == I2
    half_turn = [[1j,0],[0,-1j]]
    s2 = matmul(half_turn,half_turn)
    assert s2 == scale(-1,I2)
    assert all(matmul(s2,z) == scale(-1,z) for z in images)

    s = [[2,0],[0,0.5]]
    u = [[0,1],[-1,0]]
    v = [[1],[0],[1],[0]]
    s_ll = blocks([[0.5,0],[0,2]],ZERO2,ZERO2,s)
    assert matmul(s_ll,v) == [[0.5],[0],[2],[0]]
    assert matmul(u,[[1],[0]]) == [[0],[-1]]
    # A compact pi rotation about isospin axis 2 maps the 3-axis to minus itself.
    assert matmul(matmul(u,PAULI[2]),adjoint(u)) == scale(-1,PAULI[2])
    print("DS-G23 eight real Weyl-coordinate directions, finite spinor boost, and doublet/triplet rotations: PASS")


def kron(a,b):
    return [[value * bval for value in arow for bval in brow] for arow in a for brow in b]


def pairing_example():
    g = gamma_matrices()
    eps = scale(1j,PAULI[1])
    sing = blocks(scale(-1,eps),ZERO2,ZERO2,scale(-1,eps))
    triplet1 = kron(sing,matmul(eps,PAULI[0]))
    scalar = kron(sing,eps)
    assert transpose(triplet1) == scale(-1,triplet1)
    assert transpose(scalar) == scalar
    # Coefficient of theta_1 theta_2, with nonzero entries only at Dirac
    # components 1 and 2 in the first internal state.
    assert triplet1[0][2] - triplet1[2][0] == -2
    assert all(scalar[a][b] - scalar[b][a] == 0 for a,b in combinations(range(8),2))
    assert matmul(g[0], [[1],[0],[1],[0]]) == [[1],[0],[1],[0]]
    spin_singlet = [[0],[1],[-1],[0]]
    for axis in PAULI:
        total = add(kron(axis,I2),kron(I2,axis))
        assert matmul(total,spin_singlet) == [[0],[0],[0],[0]]
    print("DS-G24 explicit isovector Grassmann pair, vanishing internal singlet contraction, and spin-zero two-spin state: PASS")


if __name__ == "__main__":
    loop_examples()
    spinor_example()
    pairing_example()
