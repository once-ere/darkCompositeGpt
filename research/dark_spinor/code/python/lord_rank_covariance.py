#!/usr/bin/env python3
"""Rank-two operator covariance with a local spin lift and a constant frame rotation."""
from lord_audit import add, blocks, comm, matmul, scale, sub, trace
from lord_spin_curvature import gamma_matrices
from model_checks import transpose


def sandwich(left, middle, right):
    return matmul(matmul(left, middle), right)


def rank_two_covariant_derivative(value, slope, connection):
    return sub(slope, add(matmul(connection, value), matmul(value, transpose(connection))))


def main():
    gamma = gamma_matrices()
    zero2 = [[0, 0], [0, 0]]
    u = [[-1j, 0], [0, 1j]]
    u_inv = [[1j, 0], [0, -1j]]
    lift = blocks(u, zero2, zero2, u)
    lift_inv = blocks(u_inv, zero2, zero2, u_inv)
    # L(x)=S(x)L_0 S(x)^(-1) and S(x)=I+x N, with N^2=0.
    n2 = [[0, 1], [0, 0]]
    n = blocks(n2, zero2, zero2, scale(-1, transpose(n2)))
    d_lift = comm(n, lift)
    frame_signs = (1, -1, -1, 1)
    for sign, g in zip(frame_signs, gamma):
        assert scale(sign, sandwich(lift, g, lift_inv)) == g
        # Differentiate the rotation identity with the varying original gamma.
        dg = comm(n, g)
        rate = matmul(d_lift, lift_inv)
        lhs = scale(sign, add(sandwich(lift, dg, lift_inv),
                              comm(rate, sandwich(lift, g, lift_inv))))
        assert lhs == dg
    print("L-D44 local Clifford basis and fixed Lorentz rotation satisfy (4-8) and (4-22): PASS")

    value = [[1 + a + b + a*b for b in range(4)] for a in range(4)]
    slope = [[1 + a*b for b in range(4)] for a in range(4)]
    connection = scale(0.25, comm(gamma[0], gamma[3]))
    direction_sign = frame_signs[1]
    rot_value = sandwich(lift, value, transpose(lift))
    rot_slope = scale(direction_sign, add(
        sandwich(lift, slope, transpose(lift)),
        add(sandwich(d_lift, value, transpose(lift)), sandwich(lift, value, transpose(d_lift))),
    ))
    spin_rate = matmul(d_lift, lift_inv)
    rot_connection = scale(direction_sign, add(sandwich(lift, connection, lift_inv), spin_rate))
    required = scale(direction_sign, sandwich(
        lift, rank_two_covariant_derivative(value, slope, connection), transpose(lift)
    ))
    assert rank_two_covariant_derivative(rot_value, rot_slope, rot_connection) == required
    assert rot_slope != scale(direction_sign, sandwich(lift, slope, transpose(lift)))
    print("L-D45 local rank-two derivative needs both connection insertions and the frame sign: PASS")

    gamma5 = scale(1j, matmul(matmul(gamma[0], gamma[1]), matmul(gamma[2], gamma[3])))
    assert comm(lift, gamma5) == [[0] * 4 for _ in range(4)]
    assert comm(d_lift, gamma5) == [[0] * 4 for _ in range(4)]
    print("L-D46 rank-two spin similarity preserves chirality: PASS")

    # Nonidentity frame and local spin change, along the rotated spatial direction.
    eta = (1, -1, -1, -1)
    lower = [scale(factor, g) for factor, g in zip(eta, gamma)]
    primed_lower = [
        scale(sign, sandwich(lift, g, lift_inv)) for sign, g in zip(frame_signs, lower)
    ]
    primed_upper = [scale(factor, g) for factor, g in zip(eta, primed_lower)]
    local_spin_rate = scale(direction_sign, spin_rate)
    for b in range(4):
        d_original = comm(n, lower[b])
        d_primed = scale(direction_sign * frame_signs[b], sandwich(lift, d_original, lift_inv))
        d_primed = add(d_primed, comm(local_spin_rate, primed_lower[b]))
        for e in range(4):
            factor = direction_sign * frame_signs[b] * frame_signs[e]
            biv = scale(0.5, comm(lower[b], lower[e]))
            biv_new = scale(0.5, comm(primed_lower[b], primed_lower[e]))
            aux = -trace(matmul(biv, connection)) / 4
            aux_new = -trace(matmul(biv_new, rot_connection)) / 4
            assert aux_new == factor * aux - trace(matmul(biv_new, local_spin_rate)) / 4
            original_trace = trace(matmul(d_original, gamma[e])) / 4
            new_trace = trace(matmul(d_primed, primed_upper[e])) / 4
            mixed_bivector = scale(0.5, comm(primed_lower[b], primed_upper[e]))
            assert new_trace == factor * original_trace + trace(
                matmul(local_spin_rate, mixed_bivector)
            ) / 2
            assert 2 * eta[e] * aux_new + new_trace == factor * (
                2 * eta[e] * aux + original_trace
            )
    print("L-D47 combined frame and spin transformation cancels the two connection shifts: PASS")

    # Eq. (4-9) is the upper Weyl block of the infinitesimal spin lift.
    for a in range(4):
        for b in range(a + 1, 4):
            gen = scale(0.25, comm(gamma[a], gamma[b]))
            upper = [row[:2] for row in gen[:2]]
            sigma_a = [row[2:] for row in gamma[a][:2]]
            sigma_b = [row[2:] for row in gamma[b][:2]]
            bar_a = [row[:2] for row in gamma[a][2:]]
            bar_b = [row[:2] for row in gamma[b][2:]]
            assert upper == scale(0.25, sub(matmul(sigma_a, bar_b), matmul(sigma_b, bar_a)))
            assert trace(upper) == 0
            for k in range(4):
                expected = sub(scale(k == b, gamma[a]), scale(k == a, gamma[b]))
                assert comm(gen, lower[k]) == expected
    print("L-D50 local Weyl generators have the Clifford normalization of (4-9): PASS")

    # Take a symmetric rank-two test field at a point satisfying the original
    # massive bare equation. The only derivative direction is coordinate x.
    mass = 2
    bw_value = [[(1, 2, -2, -1)[i] if i == j else 0 for j in range(4)] for i in range(4)]
    bw_slope = scale(-mass, matmul(gamma[1], bw_value))
    assert bw_value == transpose(bw_value) and bw_slope == transpose(bw_slope)
    assert matmul(gamma[1], bw_slope) == scale(mass, bw_value)
    vp = sandwich(lift, bw_value, transpose(lift))
    dvp = scale(direction_sign, add(sandwich(lift, bw_slope, transpose(lift)),
          add(sandwich(d_lift, bw_value, transpose(lift)),
              sandwich(lift, bw_value, transpose(d_lift)))))
    gp = scale(direction_sign, sandwich(lift, gamma[1], lift_inv))
    assert matmul(gp, dvp) != scale(mass, vp)
    assert matmul(gp, rank_two_covariant_derivative(vp, dvp, local_spin_rate)) == scale(mass, vp)
    print("L-D51 corrected derivative preserves a rank-two BW equation with nonzero mass: PASS")




if __name__ == "__main__":
    main()
