#!/usr/bin/env python3
"""Exact rational variational checks for the static massive exchange benchmark."""
from fractions import Fraction as F
from math import factorial


def moment(n, rate):
    """Integral of r**n * exp(-rate*r) from 0 to infinity."""
    return F(factorial(n), rate**(n+1))


def check_trial(orbital, t, kappa):
    q = 2*orbital + 2
    beta = F(t, 2)
    norm = moment(q, t)
    # Derivative squared plus the spherical angular-gradient contribution.
    gradients = beta**2*norm - 2*orbital*beta*moment(q-1, t)
    gradients += orbital*(2*orbital+1)*moment(q-2, t)
    assert gradients/norm == beta**2
    # This energy is in units of m_Z**2/(8 reduced_mass).
    scaled = 4*gradients/norm - 8*kappa*moment(q-1, 1+t)/norm
    assert scaled == t*t - F(8,q)*kappa*F(t**(q+1), (1+t)**q)
    threshold = F(q*(1+t)**q, 8*t**(q-1))
    assert t == q-1 and kappa > threshold and scaled < 0
    return threshold, scaled


if __name__ == "__main__":
    assert check_trial(0, 1, F(11,10)) == (F(1), F(-1,10))
    assert check_trial(1, 3, F(5)) == (F(128,27), F(-63,128))
    print("DS-B02 l=0 sufficient threshold=1; scaled trial energy=-1/10: PASS")
    print("DS-B03 l=1 sufficient threshold=128/27; scaled trial energy=-63/128: PASS")
