# Check stress conservation for the local homogeneous curvature coupling.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/neutral_curvature_flrw.py
# Compare stdout with results/neutral_curvature_flrw_python.txt.
"""Numerical check of the covariant FLRW stress reduction and vacuum shift."""


def h(t):
    return 1.4 + .3*t + .2*t*t


def hdot(t):
    return .3 + .4*t


def c(t):
    return .02 + .03*t + .04*t*t + .01*t**3


def cdot(t):
    return .03 + .08*t + .03*t*t


def cddot(t):
    return .08 + .06*t


def v(t):
    return -.003 + .002*t + .008*t*t


# Evaluate the density and pressure obtained by varying the local curvature
# term including the time derivatives of its coefficient.
def stress(t, offset):
    return (v(t)+offset+6*c(t)*h(t)**2+6*h(t)*cdot(t),
            -v(t)-offset-2*c(t)*(2*hdot(t)+3*h(t)**2)
            -2*(cddot(t)+2*h(t)*cdot(t)))


# Use an explicit time-dependent background and order-parameter history to
# check the sourced conservation identity. Also test a constant energy and
# pressure shift.
for t in (-.3, .1, .7):
    eps = 1e-5
    rho, p = stress(t, 0)
    drho = (stress(t+eps, 0)[0]-stress(t-eps, 0)[0])/(2*eps)
    curvature = -6*(hdot(t)+2*h(t)**2)
    assert abs(drho+3*h(t)*(rho+p)-(.002+.016*t-curvature*cdot(t))) < 1e-9
    moved = stress(t, .02)
    assert abs(moved[0]-rho-.02)<1e-14 and abs(moved[1]-p+.02)<1e-14
print("DS-G82 FLRW stress Ward identity and independent constant vacuum shift: PASS")
