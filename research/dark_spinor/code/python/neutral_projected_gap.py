# Bound the positive projected vacuum gap integral operator.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/neutral_projected_gap.py
# Compare stdout with results/neutral_projected_gap_python.txt.
"""Independent midpoint checks of the two projected exchange row norms."""
from math import asinh, hypot, log1p, pi

SCALE = 0.4 / (3 * pi)


def midpoint(f, n):
    return sum(f((i + 0.5) / n) for i in range(n)) / n


# Average the exchange over the polar angle at nonzero sampled radii.
# The zero external radius is integrated separately using its limit.
def kernel(momentum, source, mass):
    spread = 4 * momentum * source
    base = (momentum - source) ** 2 + mass * mass
    return log1p(spread / base) / spread


# Bound the operator in the maximum norm by integrating its largest row;
# compare this bound with the separate finite-momentum row.
for bare, expected in ((0.1, 0.311492508995), (1.0, 0.104397765448), (5.0, 0.024072717205)):
    weight = lambda k: k * k / hypot(k, bare)
    massive = 4 * SCALE * midpoint(lambda k: weight(k) / (1 + k * k), 32768)
    massless = 2 * SCALE * midpoint(lambda k: 1 / hypot(k, bare), 32768)
    bound = massive + massless
    assert abs(massless - 2 * SCALE * asinh(1 / bare)) < 2e-11
    assert abs(bound - expected) < 2e-11
    row = lambda k: weight(k) * (4 * kernel(0.5, k, 1) + 2 * kernel(0.5, k, 0))
    half = SCALE / 2 * midpoint(lambda t: row(0.5 * t) + row(0.5 + 0.5 * t), 32768)
    assert 0 < half < bound < 1
    print(f"DS-G66 bare_mass={bare:.1f} row_norm={bound:.12f}")
    print(f"DS-G67 bare_mass={bare:.1f} row_at_half={half:.9f} positive_margin={1-bound:.12f}")
