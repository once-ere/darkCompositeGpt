# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/compact_gauge_uv.py
# Compare stdout with results/compact_gauge_uv_python.txt.
"""Independent quadrature for the one-loop reduced quartic flow."""
from math import expm1, pi


# Evaluate the reduced one-loop time by composite Simpson quadrature on a
# finite coordinate interval.
def integral(f):
    n = 8192
    return (f(0) + f(1) + 4 * sum(f(i / n) for i in range(1, n, 2))
            + 2 * sum(f(i / n) for i in range(2, n, 2))) / (3 * n)


for nd in (1, 2):
    b = 11 * 2 / 3 - 4 * 2 * nd / 3 - 2 / 6
    linear = 2 * b - 24
    minimum = 12 - linear ** 2 / 88
    polynomial = lambda x: 22 * x ** 2 + linear * x + 12
    time_at_one = integral(lambda s: 0.5 / polynomial(0.5 + 0.5 * s))
    # x=0.5+s/(1-s) sends s=1 to the formal pole.
    time_at_pole = integral(lambda s:
        1 / (22 * (0.5 + 0.5 * s) ** 2 +
             linear * (0.5 + 0.5 * s) * (1-s) + 12 * (1-s) ** 2))
    assert minimum > 0 and 0 < time_at_one < time_at_pole
    scale = lambda u: 8 * pi ** 2 / (b * 0.4 * pi) * expm1(2 * b * u)
    # Compare the minimum of the reduced scalar beta function for one and
    # two adjoint species. The ratio-one scale and formal tangent pole use
    # the same one-loop trajectory.
    print(f"DS-G76 adjoints={nd} b={b:.12f} min_reduced_beta={minimum:.12f}")
    print(f"DS-G77 adjoints={nd} log_scale_at_ratio_one={scale(time_at_one):.12f} formal_pole_log_scale={scale(time_at_pole):.12f}")
