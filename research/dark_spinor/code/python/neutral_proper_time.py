"""Independent exponential-integral and metric checks of the vacuum benchmark."""
from math import exp, log, pi, prod, sqrt

GAMMA = 0.5772156649015328606
M2 = 0.01
A = 3 / (4 * pi ** 2)


def e1(z):
    assert 0 < z <= 2
    term = total = -z
    for k in range(2, 45):
        term *= -z / k
        total += term / k
    return -GAMMA - log(z) - total


def j2(z):
    return exp(-z) - z * e1(z)


def j3(z):
    return (exp(-z) - z * j2(z)) / 2


critical = 1 / (A * j2(M2))
g = 1.25 * critical
z = 0.08
for _ in range(8):
    z += (j2(z) - 1 / (A * g)) / e1(z)
s = sqrt(z - M2)
curvature = 2 * A * s * s * e1(z)
potential = s * s / (2 * g) + A / 2 * (j3(z) - j3(M2))
assert abs(s - 0.265716426057) < 1e-12
assert abs(potential + 0.000227047622) < 1e-12


def action(inverse_diagonal):
    return -potential / sqrt(abs(prod(inverse_diagonal)))


def stress(index):
    plus, minus = [1, -1, -1, -1], [1, -1, -1, -1]
    dx = 1e-5
    plus[index] += dx
    minus[index] -= dx
    return (action(plus) - action(minus)) / dx


energy, pressure = stress(0), stress(1)
assert abs(energy - potential) < 1e-12
assert abs(energy + pressure) < 1e-12
print(f"DS-G68 critical_g={critical:.12f} saddle={s:.12f} curvature={curvature:.12f}")
print(f"DS-G69 relative_energy={energy:.12f} relative_pressure={pressure:.12f}")
