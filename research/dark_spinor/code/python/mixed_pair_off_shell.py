# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/mixed_pair_off_shell.py figures/mixed_pair_off_shell_curve.csv
# Compare stdout with results/mixed_pair_off_shell_python.txt.
"""Reintegrate selected off-shell gap rows independently of the Rust grid."""
from bisect import bisect_right
from csv import DictReader
from math import asinh, cosh, exp, hypot, log, log1p, pi, sinh
from pathlib import Path
import sys

path = Path(sys.argv[1]) if len(sys.argv) > 1 else (
    Path(__file__).resolve().parents[2] / "figures/mixed_pair_off_shell_curve.csv")
with path.open(newline="") as stream:
    data = list(DictReader(stream))
xi = [float(row["xi"]) for row in data]
gap = [float(row["paired"]) for row in data]
gap_f = (gap[len(gap) // 2 - 1] + gap[len(gap) // 2]) / 2
unit = 0.02 / sinh(3 * pi / log(5))
u = [asinh(z / unit) for z in xi]
n0, g2, vf = 5 / (2 * pi ** 2), 0.4 * pi, 0.2


def simpson(f, lo, hi, n):
    step = (hi - lo) / n
    return step * (f(lo) + f(hi)
                   + 4 * sum(f(lo + i * step) for i in range(1, n, 2))
                   + 2 * sum(f(lo + i * step) for i in range(2, n, 2))) / 3


# Evaluate the Euclidean wide-shell suppression before constructing the
# screened forward denominator.
def suppression(x):
    def angle(y):
        t = x * y / 2
        return 0 if t == 0 else 1 - asinh(t) / (t * hypot(1, t))
    if x < 0.04:
        return x ** 2 / 18 - x ** 4 / 150
    # Use the inverse hyperbolic radial variable for large x.
    end = asinh(x / 2)
    return 1 - 2 / x * simpson(lambda z: z / sinh(z) if z else 1, 0, end, 80)


assert abs(suppression(1) - simpson(lambda y: 1 - asinh(y/2)/(y/2*hypot(1,y/2))
                                  if y else 0, 0, 1, 512)) < 2e-9


def inverse_dielectric(lq):
    q = exp(lq)
    z = q / 2
    if z < 1e-4:
        lindhard = 1 - z * z / 3
    elif abs(z - 1) < 1e-12:
        lindhard = 0.5
    else:
        lindhard = 0.5 + (1 - z*z) * log((1+z)/abs(1-z)) / (4*z)
    return 1 / (1 + 8 * g2 * n0 * lindhard * suppression(vf*q/gap_f) / q**2)


start, end, panels = -33.0, log(2.3), 4096
dq = (end-start) / panels
prim = [0]
left = inverse_dielectric(start)
for i in range(1, panels + 1):
    right = inverse_dielectric(start + dq * i)
    prim.append(prim[-1] + (left + right) * dq / 2)
    left = right


# Interpolate the accumulated exchange integral after tabulating it in log
# momentum transfer.
def primitive(q):
    idx = (log(q) - start) / dq
    i = min(panels - 1, max(0, int(idx)))
    return prim[i] + (idx - i) * (prim[i+1] - prim[i])


# Interpolate the saved gap as a function of the compactified dispersion
# coordinate for the row comparison.
def profile(z):
    j = min(len(u)-2, max(0, bisect_right(u, z) - 1))
    return gap[j] + (z-u[j]) * (gap[j+1]-gap[j]) / (u[j+1]-u[j])


span = asinh(0.02 / unit)
for i in (15, len(u)//2 - 1, len(u)-16):
    p = 1 + xi[i] / vf
    def side(z, width):
        if z == 0:
            return 0
        spot = u[i] + width * z*z
        energy = unit * sinh(spot)
        k = 1 + energy / vf
        low, high = abs(p-k), p+k
        yukawa = log1p(4*p*k/(1+low**2))/(4*p*k)
        screened = (primitive(high)-primitive(low))/(2*p*k)
        d = profile(spot)
        return (g2*n0*abs(width)*z*unit*cosh(spot)*d/hypot(d,energy)
                * (4*yukawa+2*screened)/3)
    mapped = sum(simpson(lambda z: side(z, w), 0, 1, 384)
                 for w in (-span-u[i], span-u[i]))
    relative = (mapped-gap[i])/gap[i]
    assert abs(relative) < 3e-4
    print(f"DS-B44 independent_row={i} relative_difference={relative:.7e}")
