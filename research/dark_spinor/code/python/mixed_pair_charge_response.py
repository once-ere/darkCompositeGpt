# Check the density response of the charge-zero paired shell.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/mixed_pair_charge_response.py
# Compare stdout with results/mixed_pair_charge_response_python.txt.
"""Independent wide-shell integral using a Feynman parameter."""
from math import asinh, hypot


def integral(f, n=4096):
    return (f(0.0) + f(1.0) + 4 * sum(f(j / n) for j in range(1, n, 2))
            + 2 * sum(f(j / n) for j in range(2, n, 2))) / (3 * n)


# After integrating the radial dispersion with a Feynman parameter,
# average the closed response over the polar angle y.
def response(x):
    def direction(y):
        t = x * y / 2
        if not t:
            return 0.0
        return 1 - asinh(t) / (t * hypot(1, t))
    return integral(direction)


assert response(0.0) == 0.0
assert abs(response(0.001) / 0.001 ** 2 - 1 / 18) < 2e-8
print(f"DS-B40 wide_shell_quadratic_coefficient={1/18:.12f} response_at_zero=0")
# Compare the wide-shell response with the retained finite-shell values at
# the same scaled transfers.
for x, finite in ((0.1, 0.000554889907), (1, 0.049760394842),
                  (5, 0.424740342205), (20, 0.793170247476)):
    value = response(x)
    assert abs(value - finite) < 5e-8
    print(f"DS-B41 x={x} wide_shell_response={value:.12f}")
