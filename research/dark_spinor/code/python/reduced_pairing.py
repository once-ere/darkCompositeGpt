#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/reduced_pairing.py
# Compare stdout with results/reduced_pairing_python.txt.
"""Independent Legendre and static Kohn-Sham checks in a restricted shell."""
import math


# The normal-subtracted generating functional w uses the source x in units
# of the shell half-width.
def w(x):
    return -(math.hypot(1, x)-1+x*x*math.asinh(1/x))


def f(x):
    return x*math.asinh(1/x)


if __name__ == "__main__":
    lam = 5/(2*math.pi**2) * (4*math.pi/30) * math.log(5)
    x = 1/math.sinh(1/lam)
    h = 1e-7
    # The source generating functional has derivative -2 times pair density.
    assert abs((w(x+h)-w(x-h))/(2*h)+2*f(x)) < 2e-9
    composite = w(x)+2*x*f(x)-lam*f(x)**2
    hs = w(x)+x*x/lam
    ks = lam*f(x)
    assert abs(composite-hs)<1e-14 and abs(ks-x)<1e-14
    df = math.asinh(1/x)-1/math.hypot(1,x)
    hs_curvature = 2/lam-2*df
    composite_curvature = 2/df-2*lam
    assert abs(hs_curvature-2/math.hypot(1,x))<1e-14 and composite_curvature>0
    # At stationarity the source, Legendre density, and response equations
    # refer to the same pair expectation.
    print("DS-B06 three static representations agree at the saddle: PASS")
    print(f"DS-B07 positive radial curvature={hs_curvature:.12f}; projected response={composite_curvature:.12f}: PASS")
    print(f"Normalized saddle x={x:.12f}, f={f(x):.12f}, omega={hs:.12f}")
