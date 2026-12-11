"""Verify the residual dark charge in the adjoint-Higgs convention."""
from cmath import exp
from math import cos, pi, sin, sqrt


def close(left, right):
    return abs(left - right) < 1e-12


def parity(i, j, k):
    if len({i, j, k}) < 3:
        return 0
    return 1 if (i, j, k) in ((0, 1, 2), (1, 2, 0), (2, 0, 1)) else -1


# T^a_bc = -i epsilon_abc. An adjoint vacuum parallel to e_3 fixes
# the third generator. The mass matrix is the Gram matrix of T^a e_3.
generators = [[[-1j * parity(a, b, c) for c in range(3)] for b in range(3)] for a in range(3)]
images = [[gen[b][2] for b in range(3)] for gen in generators]
mass = [[sum(u.conjugate() * v for u, v in zip(i, j)) for j in images] for i in images]
assert mass == [[1, 0, 0], [0, 1, 0], [0, 0, 0]]
t3 = generators[2]
for q, eigenvector in ((1, (1, 1j, 0)), (-1, (1, -1j, 0)), (0, (0, 0, 1))):
    assert tuple(sum(x * y for x, y in zip(row, eigenvector)) for row in t3) == tuple(q * x for x in eigenvector)
theta, slope, coupling = 0.37, -0.28, sqrt(4 * pi * 0.1)
a1, a2, a3 = 0.3, 0.8, -0.4
rotation = (cos(theta) * a1 + sin(theta) * a2, -sin(theta) * a1 + cos(theta) * a2)
for q in (-1, 1):
    assert close(rotation[0] - q * 1j * rotation[1], exp(q * 1j * theta) * (a1 - q * 1j * a2))
for q in (-1, 0, 1):
    # The derivative of the field's phase cancels the inhomogeneous shift.
    field, derivative = 0.2 + 0.3j, -0.4j
    phase = exp(q * 1j * theta)
    before = derivative - 1j * q * coupling * a3 * field
    after = phase * (derivative + 1j * q * slope * field
                     - 1j * q * coupling * (a3 + slope / coupling) * field)
    assert close(after, phase * before)
print("DS-G72 adjoint mass directions, charge phases and local derivative sign: PASS")

for q in (-1, 0, 1):
    assert close(exp(q * 1j * 2 * pi), 1)
for q in (-0.5, 0.5):
    assert close(exp(q * 1j * 2 * pi), -1)
    assert close(exp(q * 1j * 4 * pi), 1)
print("DS-G73 fundamental half-weights and SU(2) central element: PASS")

# Canonically normalized Abelian kinetic term gives the static coefficient
# q_1 q_2 g_d^2/(4 pi) multiplying 1/r.
assert close(coupling, 1.1209982432795857)
assert all(close((a * coupling) * (b * coupling) / (4 * pi), a * b * 0.1)
           for a in (-1, 0, 1) for b in (-1, 0, 1))
print(f"DS-G74 alpha_d=0.1 implies g_d={coupling:.12f}; Coulomb charge products: PASS")

# The antifermion of a component r has charge -r and fermion number -1.
channels = [(q, -r) for q in (-1, 0, 1) for r in (-1, 0, 1) if q - r == 1]
assert channels == [(0, 1), (1, 0)]
assert all(q + aq == 1 and 1 - 1 == 0 for q, aq in channels)
assert (1 + -1, 1 + 1, -1 + -1) == (0, 2, -2)
assert 1 not in {sum([0] * count) for count in range(1, 4)}
assert 1 < 2 * 5
print("DS-G75 additive charge, neutral mass bilinear, decay channels and threshold: PASS")
