# Check a kinetic decoupling crossing and late dark-radiation conversion for
# the prescribed background.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/kinetic_populations.py
# Compare stdout with results/kinetic_populations_python.txt.
"""Recompute the entropy, drag crossing and reported present populations."""
from math import log, pi

M = 17204.693154
A = 0.1
MPL = 1.2209e19
ratio_late = 0.5 * (3.91 / 106.75) ** (1 / 3)
today = 2.348e-13
equal = 0.8e-9


# Use a smooth interpolation between adjacent effective relativistic counts
# before forming the expansion and drag ratios.
def smooth(t, middle, halfspan):
    u = min(1, max(0, (1 + log(t / middle) / halfspan) / 2))
    return u*u*(3-2*u)


# Compare Thomson drag from the dark radiation bath with the Hubble
# expansion rate, using the entropy-adjusted temperature ratio.
def drag(t):
    common = sum(a*smooth(t,b,c) for a,b,c in
                 ((20.5,40,.65),(24.5,.8,.65),(44.5,.055,.65),(6.5,.027,.55)))
    e = smooth(t,.00015,.65)
    gs, gr = 3.91+6.84*e+common, 3.36+7.39*e+common
    r = .5 * (gs/106.75)**(1/3)
    matter = (3.36+2*ratio_late**4)*(r/ratio_late)**4*ratio_late*equal/t
    vacuum = matter * .685/.315 * (ratio_late*today/t)**3
    total = gr + 2*r**4 + matter + vacuum
    h = (4*pi**3*total/45)**.5*(t/r)**2/MPL
    thomson = 8*pi*A*A/(3*M*M)
    return 4*thomson*(pi*pi/15)*t**4/(3*M*h)


lo, hi = .001, .3
for _ in range(50):
    mid = (lo+hi)/2
    if drag(mid)>1:
        hi = mid
    else:
        lo = mid
crossing = (lo+hi)/2
assert abs(crossing-.023549553507)<2e-12
# Convert the retained comoving yield to matter abundance independently of
# the drag crossing.
yield_now = 2.541918053458e-14
omega = M * yield_now * (2891.2 / 1.053672e-5)
assert abs(omega-.12)<5e-7
print(f"DS-G78 kinetic_crossing_gev={crossing:.12f} density_from_yield={omega:.11f}")
neff = (8/7)*(11/4)**(4/3)*ratio_late**4
assert abs(neff-.003347552430)<1e-12
print(f"DS-G79 late_temperature_ratio={ratio_late:.12f} dark_to_visible_photon_number_ratio={ratio_late**3:.12f} delta_neff={neff:.12f}")
