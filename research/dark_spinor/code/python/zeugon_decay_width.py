#!/usr/bin/env python3
# Check the adjoint gauge matrix element and the tree-level fermion width.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/zeugon_decay_width.py
# Compare stdout with results/zeugon_decay_width_python.txt.
"""Exact compact charge vertices and one-adjoint tree vector width."""
from fractions import Fraction as F
from lord_audit import add, blocks, matmul, scale, trace
from lord_spin_curvature import gamma_matrices
from noncompact_gauge import adjoint


# Use the alternating tensor to build the generators in the real adjoint
# basis.
def epsilon(a, b, c):
    if len({a, b, c}) != 3:
        return 0
    return 1 if (b-a) % 3 == 1 else -1


def norm(v):
    return matmul(adjoint(v), v)[0][0].real


# Rotate to charge eigenstates before comparing adjacent weights. Include
# the equal-mass two-body phase-space factor for open channels.
def main():
    t1,t2,t3=[[[-1j*epsilon(a,b,c) for c in range(3)] for b in range(3)] for a in range(3)]
    up=add(t1,scale(1j,t2))
    modes=[[[1],[-1j],[0]],[[0],[0],[1]],[[1],[1j],[0]]]
    for q,v in zip((-1,0,1),modes):
        assert matmul(t3,v)==scale(q,v)
    for v in modes[:2]:
        assert norm(matmul(up,v))==2*norm(v)
    assert matmul(up,modes[2])==[[0],[0],[0]]
    print("DS-G29 two adjacent adjoint charges have vector vertex magnitude g_d: PASS")

    g=gamma_matrices()
    z=[[0,0],[0,0]]
    one=[[1,0],[0,1]]
    ident=blocks(one,z,z,one)
    for mass, momentum, energy in ((3,4,5),(5,12,13),(0,5,5)):
        slash_p=add(scale(energy,g[0]),scale(-momentum,g[3]))
        slash_q=add(scale(energy,g[0]),scale(momentum,g[3]))
        u=add(slash_p,scale(mass,ident))
        v=add(slash_q,scale(-mass,ident))
        tensor=sum(trace(matmul(matmul(matmul(u,a),v),a)).real for a in g[1:])
        assert tensor==4*((2*energy)**2+2*mass**2)
    x=F(3,10)
    width=2*F(1,10)/3*(1+2*x*x)*F(4,5)
    assert width==F(118,1875)
    assert 1-4*F(5)**2<0
    print(f"DS-G30 one-adjoint tree width at m_d/m_Z=0.3: {float(width):.12f}; closed at 5: PASS")


if __name__=="__main__":
    main()
