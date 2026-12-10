#!/usr/bin/env python3
"""Exact rational witnesses for the FLRW and Schwarzschild Einstein tensors."""
from fractions import Fraction as F
from itertools import product


def einstein(met, d_met, dd_met):
    """Compute G_mn from diagonal metric entries, gradients, and Hessians."""
    idx = range(4)
    def numerator(r,u,v):
        return ((r == v)*d_met[u][r]+(r == u)*d_met[v][r]
                -(u == v)*d_met[r][u])

    def conn(r,u,v):
        return numerator(r,u,v)/(2*met[r])

    def d_conn(p,r,u,v):
        derivative = ((r == v)*dd_met[p][u][r]+(r == u)*dd_met[p][v][r]
                      -(u == v)*dd_met[p][r][u])
        return derivative/(2*met[r]) - conn(r,u,v)*d_met[p][r]/met[r]

    ricci = [[sum(d_conn(r,r,v,s)-d_conn(v,r,r,s) +
                  sum(conn(r,r,b)*conn(b,v,s)-conn(r,v,b)*conn(b,r,s) for b in idx)
                  for r in idx) for v in idx] for s in idx]
    scalar = sum(ricci[r][r]/met[r] for r in idx)
    return [[ricci[s][v] - (met[s]*scalar/2 if s == v else 0)
             for v in idx] for s in idx]


def derivatives():
    return [[F(0)]*4 for _ in range(4)], [[[F(0)]*4 for _ in range(4)] for _ in range(4)]


if __name__ == "__main__":
    a, da, dda = F(2), F(3), F(5)
    dm, ddm = derivatives()
    dm[0][1:] = [-2*a*da]*3
    ddm[0][0][1:] = [-2*(da**2+a*dda)]*3
    expected = [3*(da/a)**2]+[-2*a*dda-da**2]*3
    assert einstein([F(1)]+[-a*a]*3, dm, ddm) == [
        [expected[i] if i == j else 0 for j in range(4)] for i in range(4)]
    print("L-D24 FLRW Einstein tensor at a rational jet: PASS")

    r, mass, sn, cs = F(9), F(4), F(3,5), F(4,5)
    f, fp, fpp = 1-2*mass/r, 2*mass/r**2, -4*mass/r**3
    dm, ddm = derivatives()
    dm[1]=[fp,fp/f**2,-2*r,-2*r*sn**2]
    dm[2][3]=-2*r**2*sn*cs
    ddm[1][1]=[fpp,fpp/f**2-2*fp**2/f**3,-2,-2*sn**2]
    ddm[1][2][3]=ddm[2][1][3]=-4*r*sn*cs
    ddm[2][2][3]=-2*r**2*(cs**2-sn**2)
    assert einstein([f,-1/f,-r*r,-r*r*sn**2],dm,ddm)==[[0]*4 for _ in range(4)]
    print("L-D25 Schwarzschild Einstein tensor vanishes at a rational exterior point: PASS")

    # Try three independent rational assignments to the kinetic gradients
    # and the two potential gradients in the homogeneous energy equation.
    for dq,dw,ddq,ddw,vq,vw in product((F(-2),F(0),F(3,5)),repeat=6):
        h=F(4,3)
        rho_plus_p=2*(dq**2+dw**2)
        derivative=2*dq*ddq+2*dw*ddw+vq*dq+vw*dw
        eom_q=ddq+3*h*dq+vq/2
        eom_w=ddw+3*h*dw+vw/2
        assert derivative+3*h*rho_plus_p==2*(dq*eom_q+dw*eom_w)
    print("L-D26 homogeneous canonical scalar continuity identity: PASS")
