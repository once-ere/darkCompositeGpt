"""Independent 2-by-2 spin-block check of the Revision 3 axial vertex."""
import math
from neutral_vacuum import radial_integral


def matmul(a, b):
    return [[sum(aij * bji for aij, bji in zip(row, col)) for col in zip(*b)] for row in a]


def trace_product_blocks(momentum, mass, field):
    # A spatial rotation puts momentum on the z axis. The two spin
    # blocks then differ only in the sign of their relative momentum.
    energy = math.sqrt(momentum**2 + mass**2 + field**2)
    vertex = [[0, -1j], [1j, 0]]
    total = 0
    for spin in (-1, 1):
        block = [[mass, spin * momentum - 1j * field],
                 [spin * momentum + 1j * field, -mass]]
        projectors = [[[((i == j) + sign * block[i][j] / energy) / 2
                        for j in range(2)] for i in range(2)] for sign in (-1, 1)]
        product = matmul(matmul(projectors[0], vertex), matmul(projectors[1], vertex))
        total += product[0][0] + product[1][1]
    return total


if __name__ == "__main__":
    m = 0.1
    prefactor = 3 / math.pi**2

    def gap_integral(mass):
        return radial_integral(lambda p: p**2 / math.hypot(p, mass))

    target = gap_integral(m) / 1.25
    low, high = m, 2.0
    for _ in range(48):
        midpoint = (low + high) / 2
        if gap_integral(midpoint) > target:
            low = midpoint
        else:
            high = midpoint
    mass = (low + high) / 2
    field = math.sqrt(mass**2 - m**2)
    for p in (0.0, 0.19, 0.61, 1.0):
        expected = 2 * (1 - field**2 / (p**2 + mass**2))
        assert abs(trace_product_blocks(p, m, field) - expected) < 1e-14

    def moment(probe):
        return radial_integral(
            lambda p: p**2 / (math.hypot(p, mass) * (4 * (p**2 + mass**2) - probe**2))
        )

    coefficient = prefactor / 4 * radial_integral(lambda p: p**2 * (p**2 + m**2) / math.hypot(p, mass)**5)
    pole = 2 * field
    threshold = 2 * mass
    print("DS-G58 spin-block trace agrees with 2(1-s²/E²).")
    print(f"DS-G59 pole={pole:.12f} threshold={threshold:.12f} binding={threshold-pole:.12f} "
          f"residue={1/(prefactor*moment(pole)):.12f} static_kernel={prefactor*pole**2*moment(0):.12f} "
          f"time_coefficient={coefficient:.12f}")
