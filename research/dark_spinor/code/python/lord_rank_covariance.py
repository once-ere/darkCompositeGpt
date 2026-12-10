#!/usr/bin/env python3
"""Rank-two operator covariance with a local spin lift and a constant frame rotation."""
from lord_audit import add, blocks, comm, matmul, scale, sub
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


if __name__ == "__main__":
    main()
