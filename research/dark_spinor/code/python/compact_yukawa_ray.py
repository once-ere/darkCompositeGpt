# Build the spin and adjoint matrices for the Weyl Yukawa contractions.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/compact_yukawa_ray.py
# Compare stdout with results/compact_yukawa_ray_python.txt.
"""Independent Weyl-matrix contractions for the real adjoint Yukawa."""
import itertools
from math import sqrt


def ep(i, j, k):
    if len({i, j, k}) < 3:
        return 0
    return 1 if (i, j, k) in ((0, 1, 2), (1, 2, 0), (2, 0, 1)) else -1


def times(a, b):
    return [[sum(a[i][k]*b[k][j] for k in range(len(a))) for j in range(len(a))]
            for i in range(len(a))]


def H(a):
    return [[a[j][i].conjugate() for j in range(len(a))] for i in range(len(a))]


def trace(a):
    return sum(a[i][i] for i in range(len(a)))


s = [[0, 1], [-1, 0]]
# The alternating symbol gives the three Hermitian adjoint generators. Form
# the Weyl Yukawa matrices as a product of the spin and internal tensors.
t = [[[-1j*ep(a,i,j) for j in range(3)] for i in range(3)] for a in range(3)]
Y = [[[s[i//3][j//3]*g[i%3][j%3] for j in range(6)] for i in range(6)] for g in t]
for a,b in itertools.product(range(3), repeat=2):
    assert trace(times(H(Y[a]),Y[b])) == (4 if a == b else 0)
for a in Y:
    sandwich = [times(times(b,H(a)),b) for b in Y]
    assert all(sum(b[i][j] for b in sandwich) == a[i][j] for i in range(6) for j in range(6))
    norm = times(H(a), a)
    assert trace(times(norm,norm)) == 4
print("DS-G83 Weyl trace equals four per adjoint and Yukawa sandwich equals one: PASS")
# Evaluate the fixed ratios of Yukawa and scalar couplings to the gauge
# coupling for one and two adjoint species.
for n in (1,2):
    b=(21-8*n)/3
    z=(12-b)/(4+4*n)
    linear=2*b-24+16*n*z
    constant=12-16*n*z*z
    lo,hi=0.,2.
    for _ in range(50):
        m=(lo+hi)/2
        if 22*m*m+linear*m+constant<0:
            lo=m
        else:
            hi=m
    r=(lo+hi)/2
    assert 44*r+linear>0 and 2*(12-b)>0
    print(f"DS-G84 adjoints={n} r={r:.12f} z={z:.12f} mass_split_over_mz={sqrt(z):.12f}")
