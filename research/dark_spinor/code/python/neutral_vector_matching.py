"""Exact Dirac and adjoint projections for the massive-vector contact."""
from fractions import Fraction
from functools import reduce
from math import asinh, hypot, pi
from model_checks import levi_civita_adjoint_generators, matmul


def trace(matrix):
    return sum(row[index] for index, row in enumerate(matrix))


def dirac_matrices():
    pauli = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])
    gamma = [[[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, -1, 0], [0, 0, 0, -1]]]
    for sigma in pauli:
        gamma.append([[0, 0] + row for row in sigma]
                     + [[-entry for entry in row] + [0, 0] for row in sigma])
    return gamma


if __name__ == "__main__":
    gamma = dirac_matrices()
    # The Hermitian pseudoscalar matrix B=i gamma5 is minus the ordered
    # product of all four gamma matrices in this signature.
    b = [[-element for element in row] for row in reduce(matmul, gamma)]
    signs = (1, -1, -1, -1)
    numerator = sum(sign * trace(reduce(matmul, (g, b, g, b)))
                    for sign, g in zip(signs, gamma))
    denominator = trace(matmul(b, b))**2
    assert numerator == denominator == 16
    # The Grassmann exchange gives a separate minus sign. Convert the real
    # antisymmetric compact generators into Hermitian ones for the trace.
    massive = levi_civita_adjoint_generators()[:2]
    trace_sum = -sum(trace(matmul(t, t)) for t in massive)
    assert trace_sum == 4
    singlet_projection = Fraction(int(trace_sum.real), 3**2)
    assert singlet_projection == Fraction(4, 9)
    print(f"DS-G60 matrix coefficient 1, Grassmann coefficient -1, massive singlet trace fraction {singlet_projection}")

    # The comparison deliberately uses the cutoff edge Λ/m_Z=1 as an
    # upper estimate on the dimensionless coupling from the local term.
    alpha = 0.1
    mass = 0.1
    matched = float(singlet_projection) * 4 * pi * alpha
    minimum_critical = 2 * pi**2 / 3
    critical = 2 * pi**2 / (3 * (hypot(1, mass) - mass**2 * asinh(1 / mass)))
    assert matched < minimum_critical < critical
    print(f"DS-G61 matched_g={matched:.12f} minimum_critical_g={minimum_critical:.12f} ratio_to_critical={matched/critical:.12f}")
