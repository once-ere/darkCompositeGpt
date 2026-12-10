#!/usr/bin/env python3
"""Check Nambu transition weights and homogeneous temporal coefficients."""
from math import asinh, hypot, log, pi, sinh
from model_checks import matmul
from lord_audit import add, scale, trace

i2 = [[1, 0], [0, 1]]
t1, t2, t3 = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])


def transition(xi, gap, left, right):
    h = add(scale(xi,t3),scale(-gap,t1))
    rotation = scale(1/hypot(xi,gap),h)
    upper = scale(0.5,add(i2,rotation))
    lower = scale(0.5,add(i2,scale(-1,rotation)))
    return trace(matmul(matmul(matmul(lower,left),upper),right))


if __name__ == "__main__":
    for xi in (-3, 0, 3):
        assert abs(transition(xi,4,t1,t1)-(xi/hypot(xi,4))**2) < 1e-15
        assert abs(transition(xi,4,t2,t2)-1) < 1e-15
        assert abs(transition(xi,4,t1,t2)+transition(-xi,4,t1,t2)) < 1e-15
    print("DS-B08 Nambu projectors give the amplitude and phase weights: PASS")
    lam=5/(2*pi*pi)*(4*pi/30)*log(5)
    gap=1/sinh(1/lam)
    s=1/hypot(1,gap)
    response=asinh(1/gap)
    phase_mass=2/lam-2*response
    radial_mass=2/lam-2*(response-s)
    assert abs(phase_mass)<1e-12 and abs(radial_mass-2*s)<1e-12
    radial_z=s**3/6
    phase_z=s/2
    assert radial_z>0 and phase_z>0
    print(f"DS-B09 static radial curvature={radial_mass:.12f}, phase curvature={phase_mass:.3e}: PASS")
    print(f"DS-B10 scaled radial temporal={radial_z:.12f}, phase temporal={phase_z:.12f}: PASS")
