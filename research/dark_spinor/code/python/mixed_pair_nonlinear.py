# Verify finite-amplitude plane-wave free energy with independent
# quadrature.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/mixed_pair_nonlinear.py
# Compare stdout with results/mixed_pair_nonlinear_python.txt.
"""Cross-check nonlinear plane-wave energies using angular quadrature."""
from math import asinh, hypot, log, pi, sinh, sqrt


INVERSE_COUPLING = 3 * pi / log(5)
BALANCED = 1 / sinh(INVERSE_COUPLING)


def simpson_unit(f, n=1024):
    return (f(0) + f(1) + 4 * sum(f(i/n) for i in range(1,n,2))
            + 2 * sum(f(i/n) for i in range(2,n,2))) / (3*n)


# Below the excitation threshold there is no blocked quasiparticle
# contribution. Above threshold take the exact zero-temperature occupation
# condition.
def blocked(x, d):
    if x <= d:
        return 0.0
    r = sqrt((x-d)*(x+d))
    return x*r - d*d*asinh(r/d)


# Split each integral at the square-root onset before quadrature to keep
# panels on a smooth branch.
def segment(d, bottom, top):
    """Integrate the blocked portion with a regular threshold coordinate."""
    if top <= d:
        return 0.0
    lo = sqrt(max(0.0, bottom-d))
    hi = sqrt(top-d)
    def integrand(t):
        z = lo + t*(hi-lo)
        return 2*z*(hi-lo)*blocked(d+z*z,d)
    return simpson_unit(integrand)


# Average over the angle between pair momentum and constituent momentum. The
# mismatch and Doppler shift combine before applying the blocking condition.
def energy(d, u, b):
    if d == 0.0:
        return 0.0
    if u:
        a, c = b-u, b+u
        average = (segment(d,max(0.0,a),max(0.0,c))
                   + segment(d,max(0.0,-c),max(0.0,-a)))/(2*u)
    else:
        average = blocked(b,d)
    x = d*BALANCED
    return d*d*(INVERSE_COUPLING-asinh(1/x)-1/(1+hypot(1,x)))+b*b+u*u/3-average


def verify_local(d, u, b):
    base = energy(d,u,b)
    step = 1e-3
    for a,c in ((step,0),(-step,0),(0,step),(0,-step),(step,step),(-step,-step)):
        assert energy(d+a,u+c,b) > base
    return base


if __name__ == '__main__':
    b_cross, d_cross, u_cross = .705749080560, .242338786964, .906238428752
    crossing = verify_local(d_cross,u_cross,b_cross)
    assert abs(crossing-energy(1,0,b_cross)) < 2e-11
    sampled = verify_local(.174020764232,.907043882779,.73)
    assert sampled < min(0,energy(1,0,.73))
    print(f'DS-B32 quadrature_cross_energy={crossing:.12f}')
    print(f'DS-B33 quadrature_sample_energy={sampled:.12f}')
