# Match the source and curvature between spatial and proper-time cutoffs.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/neutral_regulator_match.py
# Compare stdout with results/neutral_regulator_match_python.txt.
"""Cross-check the matched source and curvature by real radial quadrature."""
from math import exp, log, pi, sqrt

C = 3 / pi ** 2
M2 = 0.01
GAMMA = 0.5772156649015328606


# Integrate up to unit spatial cutoff using the midpoint rule.
def integrate(f, n=8192):
    return (f(0) + f(1) + 4 * sum(f(i / n) for i in range(1, n, 2))
            + 2 * sum(f(i / n) for i in range(2, n, 2))) / (3 * n)


def e1(a):
    term = total = -a
    for n in range(2, 48):
        term *= -a / n
        total += term / n
    return -GAMMA - log(a) - total


def e2(a):
    return exp(-a) - a * e1(a)


def e3(a):
    return (exp(-a) - a * e2(a)) / 2


s = 0.447798737522
a = M2 + s * s
g3 = 1.25 / (C * integrate(lambda p: p * p / sqrt(p * p + M2)))
assert abs(C * integrate(lambda p: p * p / sqrt(p * p + a)) - 1 / g3) < 1e-12
# Use the common stationary field to match the second derivative of the
# potential. The proper-time scale follows from the fitted dimensionless
# dressed mass.
curvature = C * s * s * integrate(lambda p: p * p / (p * p + a) ** 1.5)
scaled_mass = 0.2
for _ in range(10):
    value = C * s * s * e1(scaled_mass) / 2 - curvature
    scaled_mass += 2 * value * scaled_mass / (C * s * s * exp(-scaled_mass))
scale = sqrt(a / scaled_mass)
gpt = 4 / (C * scale ** 2 * e2(scaled_mass))
# The normal state fixes the additive energy zero separately for each
# regulated potential before comparing them.
v3 = s * s / (2 * g3) - C * integrate(lambda p: p * p * (sqrt(p * p + a) - sqrt(p * p + M2)))
vpt = s * s / (2 * gpt) + C * scale ** 4 / 8 * (e3(scaled_mass) - e3(M2 / scale ** 2))
assert abs(scale - 1.027112314730) < 2e-12
assert abs((vpt - v3) + 0.000018862816) < 1e-12
print(f"DS-G70 source={s:.12f} common_curvature={curvature:.12f} cutoff_ratio={scale:.12f}")
print(f"DS-G71 spatial_relative_energy={v3:.12f} proper_time_relative_energy={vpt:.12f} difference={vpt-v3:.12f}")
