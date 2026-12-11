# Cubic curvature in the perturbative SL2 continuum

## Scope of the pure gravitational limit

<!-- CLAIMS: C-001 -->
Consider the torsion-free pure gravitational sector at vanishing cosmological constant. The baseline Einstein–Cartan theory has a coframe, which maps coordinate components to an orthonormal Lorentz frame, and an independent metric-compatible connection. The difference between this connection and the torsion-free connection is contorsion. Its algebraic stationary value vanishes at zero spin current. The resulting classical pure metric action is the Einstein–Hilbert action (DS-G97e).

<!-- CLAIMS: C-002 -->
In four-dimensional pure Einstein gravity around flat space, the on-shell two-loop ultraviolet divergence requires a counterterm cubic in the Riemann tensor. On shell means the external gravitons satisfy the free field equations. A counterterm is an action term whose regulator-dependent coefficient cancels a divergence. The finite renormalized coefficient of the cubic term requires a matching condition at a chosen scale. This restriction applies to a continuum that reproduces the perturbative pure Einstein sector. [Goroff and Sagnotti, Nuclear Physics B 266, 709–736](https://doi.org/10.1016/0550-3213(86)90193-8). [Abreu et al., equations 1–3](https://arxiv.org/html/2002.12374v2).

## Exact algebraic example

<!-- CLAIMS: C-003 -->
Use Lorentz-frame indices $a,b,c,d,e,f\in\{0,1,2,3\}$ and metric $\eta=\operatorname{diag}(1,-1,-1,-1)$ with inverse entries $\eta^{ab}$. Let $R_{abcd}$ be an algebraic curvature tensor at a point. It is antisymmetric in each pair, symmetric under pair exchange, and satisfies $R_{abcd}+R_{acdb}+R_{adbc}=0$. Take real $x,y$ and define $(E_1,E_2,E_3)=(x,y,-x-y)$. Set $R_{0i0i}=E_i$ for $1\leq i\leq3$ and $R_{ijij}=E_i+E_j$ for $1\leq i<j\leq3$, with off-diagonal pair components zero and all remaining components fixed by the symmetries. Define $R_{bd}=\sum_{a,c}\eta^{ac}R_{abcd}$, the Ricci contraction. Both implementations verify the algebraic Bianchi identity and zero Ricci contraction (DS-G97i).

<!-- CLAIMS: C-004 -->
Raise the last pair with the inverse metric to obtain $R_{ab}{}^{cd}$ and define the cubic contraction by summing over the full ordered ranges,
$$
\mathcal I=\sum_{a,b,c,d,e,f=0}^3 R_{ab}{}^{cd}R_{cd}{}^{ef}R_{ef}{}^{ab}.
$$
The six independent antisymmetric pairs carry the mixed diagonal entries $-E_1,-E_2,-E_3$ twice each. Summing ordered pairs multiplies the sum of their cubes by eight. Thus $\mathcal I=48xy(x+y)$. For $(x,y)=(-2s,s)$ with real scale $s$, this gives $\mathcal I=96s^3$ while $R_{bd}=0$. The example tests the local curvature invariant on the algebraic Ricci-flat locus (DS-G97i).

## Remaining continuum data

<!-- CLAIMS: C-005 -->
The on-shell scattering result and the fixed-boundary one-link calculation furnish different conditions on a continuum construction. The perturbative coefficients belong to the action. The one-link integral concerns the measure conditioned on prescribed boundary links and a fixed coframe. A joint quantum measure with fluctuating links and coframes, its renormalized matter interactions, and the corresponding fully dressed gap, screening and transverse vertex are NOT COMPUTED here (DS-G97h, DS-G97i).
