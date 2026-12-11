# Static screened pairing onset in SL2.2

## Model and angular average

<!-- CLAIMS: C-001 -->
SL2.2 allows two equal-mass fermion species of opposite intrinsic parity. Use the nonrelativistic dispersion on a fixed flat coframe, which is a basis of Lorentz-frame one-forms. Take $\hbar=c=k_{\rm B}=1$, where $k_{\rm B}$ is Boltzmann's constant. Let $m_f=3$ be the fermion mass, $k_F=2$ the common Fermi momentum, and $\mu=k_F^2/(2m_f)$ the chemical potential. The energy of a state of momentum magnitude $p$ relative to $\mu$ is $\xi_p=p^2/(2m_f)-\mu$. Let $g_d=0.4$ be the internal gauge coupling and $m_Z=0.8$ the mass of the two massive internal vector bosons. Use $N_{\rm ch}=4$ charged species components, each with spin degeneracy two (DS-B83, DS-B84, DS-B85).

<!-- CLAIMS: C-002 -->
Use the static leading-order density polarization $\chi(q)$ of the zero-temperature normal gas at spatial transfer magnitude $q$. Write $\chi_0=g_d^2 N_{\rm ch}m_fk_F/\pi^2$ and $x=q/(2k_F)$. Its closed expression is
$$
\chi(q)=\chi_0\left[\frac12+\frac{1-x^2}{4x}
 \log\left|\frac{1+x}{1-x}\right|\right],
$$
with continuous values $\chi(0)=\chi_0$ and $\chi(2k_F)=\chi_0/2$. Screen the massless exchange by replacing $g_d^2/q^2$ with $g_d^2/[q^2+\chi(q)]$. Retain static massive exchange $g_d^2/(q^2+m_Z^2)$. These are inputs to the linearized pairing problem (DS-B84, DS-B85).

<!-- CLAIMS: C-003 -->
Let $k,p>0$ be the outgoing and integrated momentum magnitudes in the angle-independent, mixed-species spin-singlet pairing channel. Use $s=q^2$, $s_-=(k-p)^2$, and $s_+=(k+p)^2$. The angular averages of the massive and screened interactions are
$$
a(k,p)=\frac{g_d^2}{4kp}\log\frac{s_++m_Z^2}{s_-+m_Z^2},
\qquad b(k,p)=\frac{g_d^2}{4kp}\int_{s_-}^{s_+}\frac{ds}{s+\chi(\sqrt{s})}.
$$
The factor $1/(4kp)$ comes from the uniform polar cosine measure $d(\cos\theta)/2$, where $\theta$ is the angle between the incoming and outgoing momenta. In a ket $|w_1w_2\rangle$, each label is the internal charge weight of one constituent, with $+$ for $+1$, $-$ for $-1$, and $0$ for zero. In the sector of total internal charge weight zero, use the symmetric charged pair $(|+-\rangle+|-+\rangle)/\sqrt2$ and the neutral pair $-|00\rangle$. The minus sign is a phase convention. The minus of the potential in this basis, which enters the pairing equation, has diagonal entries $b,0$ and both off-diagonal entries $\sqrt2 a$ (DS-B83, DS-B85).

## Linear equation and removal of the momentum cap

<!-- CLAIMS: C-004 -->
Define the gap components $\Delta_1(k)$ and $\Delta_2(k)$ as the coefficients in the two pair states above. At temperature $T>0$, linearization about the unpaired gas defines the integral operator
$$
(\mathcal K_T\Delta)(k)=\int_0^\infty
  \begin{pmatrix} b(k,p)&\sqrt2 a(k,p)\\ \sqrt2 a(k,p)&0\end{pmatrix}
  \Delta(p)\,
  \frac{p^2\,dp}{4\pi^2}\frac{\tanh(|\xi_p|/(2T))}{|\xi_p|}.
$$
The ratio at $\xi_p=0$ is $1/(2T)$. The onset is the temperature at which the leading eigenvalue of $\mathcal K_T$ equals one. The measure in this equation includes the density of radial momentum states and the static linear pair susceptibility. It uses $T$ in the susceptibility and the prescribed zero-temperature $\chi$ in the interaction (DS-B85).

<!-- CLAIMS: C-005 -->
For each fixed $T>0$, the radial measure in this equation has bounded density on $0\leq p<\infty$. The polarization is positive and continuous, so $s+\chi(\sqrt{s})$ has a lower bound of the form $c(1+s)$ for some $c>0$. Positivity for $x>1$ follows from the convergent series $\sum_{j\ge1} x^{-2j}/[(2j-1)(2j+1)]$ for the bracket in $\chi$. Both averaged interactions are bounded above by a constant times
$$
\frac{1}{kp}\log\frac{1+(k+p)^2}{1+(k-p)^2}.
$$
For comparable large momenta the bound decays as $\log R/R^2$, where $R=\max(k,p)$. When one momentum is larger than twice the other, the bound is proportional to $R^{-2}$ by $\log(1+y)\leq y$ for $y\geq0$. Integrating its square over $k,p$ gives a finite result. Thus the operator is Hilbert–Schmidt, meaning its matrix kernel is square-integrable in the product of the radial measures. Truncation at a finite momentum cap and deletion of an interval about the Fermi surface both converge in this norm as the omitted intervals shrink or move to infinity. This cutoff removal concerns the specified nonrelativistic integral equation, with its dispersion used at every momentum (DS-B85).

<!-- CLAIMS: C-006 -->
Let $w_T(p)$ be the density multiplying $dp$ in the integral equation. The norm-preserving, onto map $f\mapsto\sqrt{w_T}f$ from the weighted square-integrable space to the ordinary one sends the operator to a symmetric kernel with a square root of the weight on each side. The square of this operator has strictly positive kernels in all components because $a,b>0$. The leading eigenfunction can therefore be chosen positive in both components. The positive leading eigenvalue strictly increases as $T$ decreases, because the radial weight strictly increases and the leading eigenfunction is positive. It tends to zero as $T\to\infty$ by dominated convergence in the kernel norm. As $T\to0^+$ the charged diagonal kernel is bounded below by a positive value near $k=p=k_F$ and the radial weight integrated there grows without bound. The Rayleigh quotient of a nonnegative charged test function supported there therefore grows without bound if the test is taken constant in the original weighted space. These facts give a unique crossing by continuity in the kernel norm for $T>0$ (DS-B85).

## Numerical result and its scope

<!-- CLAIMS: C-007 -->
Set $z=\log(\mu/T)$. Resolve the Fermi surface by integrating over $u=\log(\mu/|\xi_p|)$ for $|\xi_p|\leq\mu$, with both signs of $\xi_p$, while retaining the momenta beyond $\sqrt2 k_F$ using a map to a finite quadrature interval. Rust finds $z=47.94584$ on its third grid with the near-surface truncation at $u=120$ and the mapped unbounded radial interval. Extending the shell map to $u=160$ gives $z=47.94488$. The independent Wolfram run gives $z=47.95163$. The two solvers therefore put the modeled onset at $z\approx47.95$ and $T\approx1.0\times10^{-21}$ in the same energy units as $\mu$. The accompanying figure plots the eigenvalue crossing and the sensitivity to a finite momentum cap. The comparison is a numerical check of this static model (DS-B85).

<!-- CLAIMS: C-008 -->
The transverse vertex, frequency-dependent screening in the ordered state, and the coupled microscopic gap with transverse feedback are NOT COMPUTED in this calculation.
