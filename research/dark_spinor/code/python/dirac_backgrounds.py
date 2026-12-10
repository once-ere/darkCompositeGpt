#!/usr/bin/env python3
"""Independent exact tetrad calculation at rational FLRW and Schwarzschild points."""
from fractions import Fraction as F
from itertools import product


def contracted_spin(h, dh):
    """Return coefficients along gamma^a for these diagonal coframe examples.

    h[a] is the coefficient of the coordinate one-form in coframe a.
    dh[mu][a] gives its coordinate derivative. All entries are rational.
    """
    eta = (1, -1, -1, -1)
    indices = range(4)
    metric = [sign*val**2 for sign, val in zip(eta, h)]
    d_metric = [[2*eta[a]*h[a]*dh[mu][a] for a in indices] for mu in indices]

    def christoffel(r, u, v):
        return ((r == v)*d_metric[u][r] + (r == u)*d_metric[v][r]
                - (u == v)*d_metric[r][u]) / (2*metric[r])

    def omega(mu, a, b):
        return eta[a]*h[a]*(-(a == b)*dh[mu][b]/h[b]**2 + christoffel(a, mu, b)/h[b])

    result = [F(0)]*4
    for mu, a, b in product(indices, repeat=3):
        assert omega(mu, a, b) == -omega(mu, b, a)
        if a >= b:
            continue
        weight = omega(mu, a, b)/(2*h[mu])
        # Clifford multiplication gamma^mu gamma^a gamma^b for these
        # examples. Only terms with a repeated index survive.
        if mu == a:
            result[b] += eta[a]*weight
        elif mu == b:
            result[a] -= eta[b]*weight
        else:
            assert weight == 0
    return result


def derivatives():
    return [[F(0)]*4 for _ in range(4)]


if __name__ == "__main__":
    flrw = [F(1), F(2), F(2), F(2)]
    dh = derivatives()
    dh[0][1:] = [F(3)]*3
    assert contracted_spin(flrw, dh) == [F(9, 4), 0, 0, 0]
    print("L-D20 FLRW exact point: 3 H gamma^0/2: PASS")

    r, m = F(9), F(4)
    sin_theta, cos_theta = F(3, 5), F(4, 5)
    f, sqrt_f, fp = 1-2*m/r, F(1, 3), 2*m/r**2
    assert sqrt_f**2 == f
    static = [sqrt_f, 1/sqrt_f, r, r*sin_theta]
    dh = derivatives()
    dh[1] = [fp/(2*sqrt_f), -fp/(2*sqrt_f**3), F(1), sin_theta]
    dh[2][3] = r*cos_theta
    assert contracted_spin(static, dh) == [0, sqrt_f*(1/r+fp/(4*f)), cos_theta/(2*r*sin_theta), 0]
    print("L-D21 exterior Schwarzschild exact point: radial and polar spin terms: PASS")
