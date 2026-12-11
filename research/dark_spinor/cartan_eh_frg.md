# Interacting ultraviolet flow in the reduced metric sector

<!-- CLAIMS: C-001 -->
Use a metric-sector starting point and assume its ultraviolet effective average action can be projected onto the four-dimensional Euclidean Einstein–Hilbert terms, with the gauge and background treatment of Eq. (4) and beta functions (15)–(18) of the cited calculation. Write $g(k)=k^2G(k)$ and $\lambda(k)=\Lambda(k)/k^2$, with $k$ the infrared coarse-graining momentum, $G(k)$ the running Newton coupling, and $\Lambda(k)$ the cosmological term. The two running coordinates are independent in this projection. [Saueressig et al., Foundations of Physics, Eqs. (15)–(18)](https://doi.org/10.1007/s10701-019-00263-1).

<!-- CLAIMS: C-002 -->
With $t=\log(k/k_0)$, where $k_0$ is a reference momentum, the equations implemented are
$$
\partial_t g=(2+\eta)g,\qquad
\partial_t\lambda=g(L_1+\eta L_2)-(2-\eta)\lambda,\qquad
\eta=\frac{g B_1}{1-g B_2}.
$$
For regulator amplitude $a$, use $R(y)=a(1-y)\Theta(1-y)$, where $y$ is momentum squared divided by $k^2$ and $\Theta$ is the step function. For the indices $n=1,2$ and pole powers $p=1,2$ define $\Phi_n^p(w)$ as the integral over $0\le y\le1$ of $y^{n-1}a/[a+(1-a)y+w]^p$. In $\widetilde\Phi_n^p$ the integrand has one additional factor of $1-y$. Write $w=-2\lambda$. The coefficient functions used in the root solve are (DS-G99i)
$$
\begin{aligned}
12\pi B_1&=-16\Phi_1^1(0)-24\Phi_2^2(0)+20\Phi_1^1(w)-72\Phi_2^2(w),\\
24\pi B_2&=-20\widetilde\Phi_1^1(w)+72\widetilde\Phi_2^2(w),\\
4\pi L_1&=20\Phi_2^1(w)-16\Phi_2^1(0),\\
8\pi L_2&=-20\widetilde\Phi_2^1(w).
\end{aligned}
$$
[Saueressig et al., Eqs. (15)–(18)](https://doi.org/10.1007/s10701-019-00263-1).

<!-- CLAIMS: C-003 -->
At a nonzero root $\eta=-2$, so we eliminate $g$ by setting $g=-2/(B_1-2B_2)$ and solve $g(L_1-2L_2)-4\lambda=0$. For $a=1$, the root is $(g_*,\lambda_*)=(0.707320880987,0.193200507151)$. The critical exponents are defined as minus the eigenvalues of the two-coordinate beta-function Jacobian and are $1.475302426\pm3.043205846 i$. They give local attraction toward the root as $k$ increases. Across the five sampled amplitudes between $0.75$ and $1.25$, $g_*\lambda_*$ ranges from $0.131206375$ to $0.139948982$ and both critical exponents retain positive real parts. The largest absolute component residual is $5.6\times10^{-16}$, and doubling the quadrature panels moves either coordinate by at most $2.1\times10^{-11}$ (DS-G99i).

<!-- CLAIMS: C-004 -->
For $a=1$, independent local Wolfram IDA integration starts at $(g_*+0.02,\lambda_*-0.01)$. The Euclidean distance from the fixed point falls from $2.2361\times10^{-2}$ at $t=0$ to $5.84\times10^{-9}$ at $t=10$. On the fixed trajectory, $G(k)=g_*/k^2$ and $\Lambda(k)=\lambda_*k^2$ by definition. This trajectory refers to the two-coordinate projection (DS-G99j).

<!-- CLAIMS: C-005 -->
The full connection’s interacting continuum limit, the flow of discarded operators, and physical Lorentzian unitarity are **NOT COMPUTED**.
