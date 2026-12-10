#!/usr/bin/env python3
"""Independent antiderivative check for the massive exchange angular projection."""
from math import asinh, hypot, log, log1p, pi, sinh


def endpoint_projection(alpha, kf, mz):
    """Evaluate the logarithmic antiderivative at each end of the angle range."""
    a, b = mz*mz + 2*kf*kf, 2*kf*kf
    return (8*pi*alpha/(3*b))*(log(a+b) - log(a-b))


if __name__ == "__main__":
    alpha, kf, mz, mass, cutoff = 0.1, 1, 1, 5, 0.02
    strength = 4*pi*alpha/(3*kf*kf)*log1p(4*kf*kf/(mz*mz))
    assert abs(strength-endpoint_projection(alpha,kf,mz)) < 1e-13
    lam = mass*kf/(2*pi*pi)*strength
    gap = 1/sinh(1/lam)
    assert abs(asinh(1/gap)-1/lam) < 1e-12
    root = hypot(1,gap)
    scaled_energy = gap*gap/lam - (gap*gap/(root+1) + gap*gap*asinh(1/gap))
    assert abs(scaled_energy + gap*gap/(root+1)) < 1e-15
    assert scaled_energy < 0
    print(f"DS-B04 positive singlet projection={strength:.12f}, lambda={lam:.12f}: PASS")
    print(f"DS-B05 gap/omega={gap:.12f}, gap={gap*cutoff:.12f}, scaled energy={scaled_energy:.12f}: PASS")
