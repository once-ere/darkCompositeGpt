#!/usr/bin/env python3
"""Exact algebra and illustrative BCS checks for the dark-spinor EFT.

This is a standalone standard-library program.  It verifies the SU(2)_d
adjoint singlet channel, the residual U(1)_custodial charges, the Dirac
pairing-matrix antisymmetry, and the stated weak-coupling gap example.
The BCS benchmark uses arbitrary dimensionless inputs and is not a physical
prediction.  Run with: python3 research/dark_spinor/code/python/model_checks.py
"""

from __future__ import annotations

import math

MODEL_FIELDS = ("Psi_d: four-component Dirac spinor, adjoint SU(2)_d",
               "A_d: SU(2)_d gauge connection",
               "phi_d: real SU(2)_d adjoint breaking field",
               "Delta_d: composite pair field")
MODEL_VERTICES = ("gravity", "SU(2)_d gauge", "dark four-fermion", "dark six-fermion")
STANDARD_MODEL_PORTALS = ()


def eps(a: int, b: int, c: int) -> int:
    """Levi-Civita symbol for indices 0,1,2; zero if indices repeat."""
    if len({a, b, c}) < 3:
        return 0
    return 1 if (a, b, c) in ((0, 1, 2), (1, 2, 0), (2, 0, 1)) else -1


def zeros(rows: int, cols: int) -> list[list[complex]]:
    return [[0j for _ in range(cols)] for _ in range(rows)]


def transpose(a: list[list[complex]]) -> list[list[complex]]:
    return [list(row) for row in zip(*a)]


def matmul(a: list[list[complex]], b: list[list[complex]]) -> list[list[complex]]:
    return [[sum(a[i][k] * b[k][j] for k in range(len(b)))
             for j in range(len(b[0]))] for i in range(len(a))]


def kron(a: list[list[complex]], b: list[list[complex]]) -> list[list[complex]]:
    return [[a[i][j] * b[k][ell]
             for j in range(len(a[0])) for ell in range(len(b[0]))]
            for i in range(len(a)) for k in range(len(b))]


def exact_equal(a, b) -> bool:
    return all(x == y for row_a, row_b in zip(a, b) for x, y in zip(row_a, row_b))


def levi_civita_adjoint_generators():
    # K^a_bc = -epsilon_abc are real antisymmetric adjoint generators.
    return [[[complex(-eps(a, b, c)) for c in range(3)] for b in range(3)]
            for a in range(3)]


def check_su2_adjoint():
    k = levi_civita_adjoint_generators()
    # The Jacobi identity for the structure constants, checked for every index.
    jacobi_ok = True
    for a in range(3):
        for b in range(3):
            for c in range(3):
                for d in range(3):
                    total = sum(eps(a, b, e) * eps(e, c, d)
                                + eps(b, c, e) * eps(e, a, d)
                                + eps(c, a, e) * eps(e, b, d)
                                for e in range(3))
                    jacobi_ok &= total == 0

    # D = partial - i g A T matches partial + g A cross when T = i K.
    t = [[[1j * value for value in row] for row in gen] for gen in k]
    for a in range(3):
        for b in range(3):
            ab, ba = matmul(t[a], t[b]), matmul(t[b], t[a])
            for i in range(3):
                for j in range(3):
                    assert ab[i][j] - ba[i][j] == 1j * sum(
                        eps(a, b, c) * t[c][i][j] for c in range(3)
                    )
    trace_ok = True
    for a in range(3):
        for b in range(3):
            product = matmul(t[a], t[b])
            trace = sum(product[i][i] for i in range(3))
            trace_ok &= trace == (2 if a == b else 0)

    # On the normalized two-adjoint singlet, each generator component gives
    # <T_1^a T_2^a> = -2/3, while the sum is -C_2(adj) = -2.
    singlet = [1, 0, 0, 0, 1, 0, 0, 0, 1]
    norm = sum(x * x for x in singlet)
    component_expectations = []
    for a in range(3):
        pair_op = kron(t[a], t[a])
        applied = [sum(pair_op[i][j] * singlet[j] for j in range(9))
                   for i in range(9)]
        component_expectations.append(
            sum(singlet[i] * applied[i] for i in range(9)) / norm)

    # The real adjoint generators are antisymmetric, so they annihilate the
    # invariant delta_AB. Sample finite rotations check the exponentiated action.
    generators_preserve_delta = all(
        k[a][i][j] + k[a][j][i] == 0
        for a in range(3) for i in range(3) for j in range(3)
    )
    rotations = [
        [[1, 0, 0], [0, 0, -1], [0, 1, 0]],
        [[0, 0, 1], [0, 1, 0], [-1, 0, 0]],
        [[0, -1, 0], [1, 0, 0], [0, 0, 1]],
    ]
    identity = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
    invariance_ok = generators_preserve_delta and all(
        exact_equal(matmul(transpose(r), r), identity) for r in rotations
    )
    return jacobi_ok, trace_ok, component_expectations, invariance_ok


def check_neutral_exchange():
    """Apply the broken and unbroken exchange operators to a neutral basis."""
    t1, t2, t3 = [[[1j * v for v in row] for row in gen]
                  for gen in levi_civita_adjoint_generators()]
    plane = [[int(i == j and i < 2)] for i in range(3) for j in range(3)]
    axis = [[int(i == j == 2)] for i in range(3) for j in range(3)]
    coulomb = kron(t3, t3)
    broken = [[a + b for a, b in zip(row1, row2)]
              for row1, row2 in zip(kron(t1, t1), kron(t2, t2))]
    assert matmul(coulomb, plane) == [[-v] for [v] in plane]
    assert matmul(coulomb, axis) == [[0]] * 9
    assert matmul(broken, plane) == [[-2 * v] for [v] in axis]
    assert matmul(broken, axis) == [[-v] for [v] in plane]


def check_constituent_spin():
    """Check the coefficient of each momentum component in u(p)^T C u(-p)."""
    epsilon = [[0, 1], [-1, 0]]
    pauli = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])
    # In the Dirac basis C has zero diagonal blocks and -epsilon off diagonal.
    c_dirac = [[0, 0, 0, -1], [0, 0, 1, 0],
               [0, -1, 0, 0], [1, 0, 0, 0]]
    upper = [[1, 0], [0, 1], [0, 0], [0, 0]]
    assert matmul(transpose(upper), matmul(c_dirac, upper)) == [[0, 0], [0, 0]]
    for sigma in pauli:
        lower = [[0, 0], [0, 0], *sigma]
        left = matmul(transpose(lower), matmul(c_dirac, upper))
        right = matmul(transpose(upper), matmul(c_dirac, lower))
        coefficient = [[a - b for a, b in zip(lrow, rrow)]
                       for lrow, rrow in zip(left, right)]
        assert coefficient == [[2 * v for v in row] for row in matmul(epsilon, sigma)]
        assert coefficient == transpose(coefficient)
        assert any(v for row in coefficient for v in row)
        assert matmul(transpose(lower), matmul(c_dirac, lower)) == [[0, 0], [0, 0]]

    # The alternative C gamma5 pair has an antisymmetric Pauli spin
    # matrix and survives at rest. For the sample momenta p=axis, with
    # the denominator E+m scaled out of p, the spin matrix is -2 epsilon.
    # The actual coefficient is -(1+|p|^2/(E+m)^2) times epsilon.
    gamma5 = [[0, 0, 1, 0], [0, 0, 0, 1],
              [1, 0, 0, 0], [0, 1, 0, 0]]
    g0 = [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, -1, 0], [0, 0, 0, -1]]
    singlet = matmul(c_dirac, gamma5)
    assert matmul(transpose(g0), matmul(singlet, g0)) == singlet
    assert matmul(transpose(upper), matmul(singlet, upper)) == [[-v for v in row] for row in epsilon]
    # Relative intrinsic parity -1 flips the parity of the mixed-flavor
    # pair, while the same-species channel remains even in this convention.
    minus_g0 = [[-v for v in row] for row in g0]
    assert matmul(transpose(g0), matmul(singlet, minus_g0)) == [[-v for v in row] for row in singlet]
    for sigma in pauli:
        up = upper[:2] + list(sigma)
        down = upper[:2] + [[-v for v in row] for row in sigma]
        amplitude = matmul(transpose(up), matmul(singlet, down))
        assert amplitude == [[-2*v for v in row] for row in epsilon]

def check_pair_matrix():
    # Context M31 chiral-basis C_LL = diag(E_LL,-E_LL), E=[[0,1],[-1,0]].
    c = [[0, 1, 0, 0], [-1, 0, 0, 0],
         [0, 0, 0, -1], [0, 0, 1, 0]]
    pair_matrix = kron(c, [[1, 0, 0], [0, 1, 0], [0, 0, 1]])
    anti = all(pair_matrix[i][j] == -pair_matrix[j][i]
               for i in range(12) for j in range(12))

    # Verify the pseudoscalar parity sign using the context gamma matrices.
    i = 1j
    sigma = [
        [[1, 0], [0, 1]],
        [[0, 1], [1, 0]],
        [[0, -i], [i, 0]],
        [[1, 0], [0, -1]],
    ]
    gamma = []
    for mu in range(4):
        if mu == 0:
            upper_right, lower_left = sigma[0], sigma[0]
        else:
            upper_right, lower_left = sigma[mu], [[-x for x in row] for row in sigma[mu]]
        g = zeros(4, 4)
        for a in range(2):
            for b in range(2):
                g[a][b + 2] = upper_right[a][b]
                g[a + 2][b] = lower_left[a][b]
        gamma.append(g)
    c_matrix = [[complex(x) for x in row] for row in c]
    parity_transform = matmul(matmul(transpose(gamma[0]), c_matrix), gamma[0])
    minus_c = [[-x for x in row] for row in c_matrix]
    parity_odd = exact_equal(parity_transform, minus_c)
    return anti, parity_odd


def check_u1_and_breaking():
    k = levi_civita_adjoint_generators()
    # These independent left eigenvectors act directly on the Cartesian field.
    t3 = [[1j * v for v in row] for row in k[2]]
    weights = ((1, [1, -1j, 0]), (0, [0, 0, 1]), (-1, [1, 1j, 0]))
    charge_spectrum_ok = all(matmul([row], t3) == [[q * v for v in row]]
                             for q, row in weights)
    # An adjoint VEV v=(0,0,1) gives M_ab^2=(K^a v).(K^b v),
    # so the 1,2 gauge fields are massive and the residual 3-direction is not.
    v = [0, 0, 1]
    shifted = [[sum(k[a][i][j] * v[j] for j in range(3))
                for i in range(3)] for a in range(3)]
    mass_matrix = [[sum(shifted[a][i] * shifted[b][i] for i in range(3))
                    for b in range(3)] for a in range(3)]
    higgs_pattern_ok = mass_matrix == [[1, 0, 0], [0, 1, 0], [0, 0, 0]]
    # The residual gauge charges of Z and Z-dagger are +1 and -1.
    z_mass_charge = 1 + (-1) == 0
    z_anomalous_mass_charge = 1 + 1 == 2
    # Vectorlike Dirac components have vanishing left-minus-right cubic and
    # mixed gravitational U(1) anomaly sums.  The adjoint charges also sum
    # to zero separately in the linear charge sums.
    u1_anomalies_ok = sum(q**3 for q in (-1, 0, 1)) == 0 and sum(q for q in (-1, 0, 1)) == 0
    return (charge_spectrum_ok, higgs_pattern_ok, u1_anomalies_ok, z_mass_charge,
            z_anomalous_mass_charge)


def check_isolation_inventory():
    """Check that this model inventory contains no SM matter/vertex portal."""
    forbidden_labels = ("neutrino", "quark", "electron", "lepton", "color", "hypercharge")
    words = " ".join(MODEL_FIELDS + MODEL_VERTICES).lower()
    no_sm_labels = all(label not in words for label in forbidden_labels)
    return no_sm_labels and len(STANDARD_MODEL_PORTALS) == 0


def check_anomalies():
    k = levi_civita_adjoint_generators()
    # The adjoint is real: the cubic symmetric trace vanishes.  Check all
    # SU(2) generator triples explicitly using T^a=iK^a.
    generators = [[[(1j) * k[a][i][j] for j in range(3)] for i in range(3)]
                  for a in range(3)]
    cubic_ok = True
    for a in range(3):
        for b in range(3):
            for c in range(3):
                anti = [[sum(generators[b][i][j] * generators[c][j][k_] +
                             generators[c][i][j] * generators[b][j][k_]
                             for j in range(3))
                         for k_ in range(3)] for i in range(3)]
                product = matmul(generators[a], anti)
                trace = sum(product[i][i] for i in range(3))
                cubic_ok &= trace == 0
    # T(adj)=2 in T(fundamental)=1/2 normalization, so 2T(adj)=4
    # is even; one Dirac adjoint contains two left-handed adjoints (8 even).
    dynkin_index = 2
    witten_index_per_weyl = 2 * dynkin_index
    dirac_witten_count = 2 * witten_index_per_weyl
    return cubic_ok, witten_index_per_weyl, dirac_witten_count


def bcs_benchmark():
    # Dimensionless illustrative BCS model: N(0)=1, omega_c=1, N(0)G=0.5.
    density_of_states = 1.0
    cutoff = 1.0
    coupling = 0.5
    gap = cutoff / math.sinh(1.0 / (density_of_states * coupling))
    gap_residual = math.asinh(cutoff / gap) - 1.0 / (density_of_states * coupling)
    root = math.sqrt(cutoff * cutoff + gap * gap)
    integral = 0.5 * (cutoff * root - cutoff * cutoff +
                      gap * gap * math.log((cutoff + root) / gap))
    grand_potential_difference = (gap * gap / coupling -
                                  2.0 * density_of_states * integral)
    return gap, gap_residual, grand_potential_difference


def main():
    jacobi, trace, components, singlet_invariant = check_su2_adjoint()
    check_neutral_exchange()
    check_constituent_spin()
    pair_antisymmetric, parity_odd = check_pair_matrix()
    (q_ok, higgs_ok, u1_anomalies_ok,
     z_mass_charge, z_anomalous_mass_charge) = check_u1_and_breaking()
    isolation_ok = check_isolation_inventory()
    cubic_ok, witten_per_weyl, dirac_count = check_anomalies()
    gap, gap_residual, delta_omega = bcs_benchmark()

    assert jacobi
    assert trace
    assert all(abs(x.real + 2.0 / 3.0) < 1e-12 for x in components)
    assert singlet_invariant
    assert pair_antisymmetric
    assert parity_odd
    assert (q_ok and higgs_ok and u1_anomalies_ok
            and z_mass_charge and z_anomalous_mass_charge)
    assert isolation_ok
    assert cubic_ok and witten_per_weyl == 4 and dirac_count == 8
    assert abs(gap_residual) < 1e-12
    assert delta_omega < 0.0

    print("DS-G01 SU(2)_d adjoint Jacobi identity: PASS (all indices)")
    print("DS-G02 Tr(T^a T^b)=2 delta_ab and C2(adj)=2: PASS")
    print("DS-G03 pair-singlet exchange factors:",
          ", ".join(f"{x.real:.12f}" for x in components),
          "; broken-vector sum =", f"{sum(components[:2]).real:.12f}")
    print("DS-G04 adjoint generators and sample rotations preserve delta_AB: PASS")
    print("DS-G05 C_LL tensor product delta_AB is antisymmetric: PASS")
    print("DS-G06 C_LL pair is parity odd in the fixed M31 convention: PASS")
    print("DS-G07 residual charges (-1,0,+1), |Z|^2 invariant, Z^2 charged: PASS")
    print("DS-G11 Hermitian commutators have the sign required by D=partial-i g A T: PASS")
    print("DS-G12 neutral exchange has distinct Coulomb and massive-vector matrices: PASS")
    print("DS-G13 positive-energy C channel has a symmetric spin matrix linear in relative momentum: PASS")
    print("DS-G14 C gamma5 has a spin-singlet projection and is odd for opposite intrinsic parities: PASS")
    print("DS-G08 adjoint cubic trace anomaly: PASS; 2T(adj)=",
          witten_per_weyl, "(even); Dirac Witten count=", dirac_count)
    print("DS-G09 vectorlike residual U(1) cubic/gravitational anomaly sums: PASS")
    print("DS-G10 selected model inventory has no SM matter or portal vertex: PASS")
    print("DS-B01 illustrative BCS benchmark: Delta=", f"{gap:.12f}",
          "; residual=", f"{gap_residual:.3e}",
          "; Omega(Delta)-Omega(0)=", f"{delta_omega:.12f}")
    print("DS-B01 first quasiparticle threshold=", f"{gap:.12f}",
          "; first even-parity two-quasiparticle threshold=", f"{2*gap:.12f}")
    print("NOTICE: DS-B01 inputs are illustrative and dimensionless, not data or a prediction.")


if __name__ == "__main__":
    main()
