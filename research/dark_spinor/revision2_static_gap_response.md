# Linear static response of the off-shell paired gap

<!-- CLAIMS: C-001 -->
Use the balanced two-species shell and the static paired-screening closure of the off-shell gap calculation. Let $\boldsymbol d$ denote the grid gap and $\boldsymbol\Phi(\boldsymbol d)$ the gap update. Introduce a spatially uniform dimensionless source $\epsilon$ that multiplies the output interaction by $1+\epsilon$. Hold the density, shell, and normal Debye-mass normalization fixed. The resulting derivative describes the response to this interaction source (DS-B44, DS-B48).

<!-- CLAIMS: C-002 -->
At the saddle $\boldsymbol d=\boldsymbol\Phi(\boldsymbol d)$, the linear response $\boldsymbol h=\partial_\epsilon\boldsymbol d$ obeys $(I-J)\boldsymbol h=\boldsymbol d$, with $J=\partial_{\boldsymbol d}\boldsymbol\Phi$. At fixed screening, the fermion factor $d_j/\sqrt{\xi_j^2+d_j^2}$ has derivative $\xi_j^2/(\xi_j^2+d_j^2)^{3/2}$. The screening correction to $J$ has rank at most one because the kernel depends on the profile through the single scalar $d_F$, the mean of the two central grid gaps (DS-B48).

<!-- CLAIMS: C-003 -->
At the 96-point benchmark, $h_F/d_F=4.41742849$ for frozen paired screening and $4.46480663$ with screening feedback, an increase of about $1.07\%$. Nonlinear re-solves at $\epsilon=\pm5\times10^{-5}$ give finite-difference slopes within an absolute $1.2\times10^{-7}$ in this normalization. The weighted matrix norm $\max_i\sum_j|J_{ij}|d_j/d_i$ is $0.77364864$ when screening is frozen and $0.77606533$ with feedback. This establishes local linear stability of the numerical fixed-point iteration in the chosen grid and static closure. A dynamical conserving response remains NOT COMPUTED (DS-B48, DS-B49).
