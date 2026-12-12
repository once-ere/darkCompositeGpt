# Spatial heat smoothing with temporal reflection positivity

## A pair measure with a time-slice interaction

<!-- CLAIMS: C-001 -->
Use a periodic four-dimensional Euclidean box of side $\beta=2\pi$ and choose one coordinate as Euclidean time. Fix the homogeneous pair field to $(m,0)$ and write its two real fluctuations as $u=(a,b)$. The Gaussian reference at Euclidean squared transfer $s$ uses the prescribed scalar covariances $D_\sigma(s)/N$ and $D_\pi(s)/N$. Each $D_j(s)=\int d\mu_j(\nu)/(s+\nu)$ for a finite positive measure of squared spectral mass $\nu$. The discrete and continuum reference fields exclude the spatially constant fluctuation at every time. This removes the zero spatial momentum sector, including the massless phase pole in that sector, while allowing the added interaction to be defined within each time slice. The mean and its angular direction are fixed inputs (DS-B99q, DS-B98o, DS-B98t).

<!-- CLAIMS: C-002 -->
At fixed heat time $\tau>0$ define $H_{\tau,\mathrm{sp}}$ by the spatial Fourier multiplier $e^{-\tau|\mathbf k|^2}$, where $\mathbf k$ denotes three-dimensional spatial momentum. The operator acts within each fixed Euclidean time. Add the bounded-below energy $\gamma A$ for $\gamma>0$, with $A=\int |H_{\tau,\mathrm{sp}}u|^4\,d^4x$. A normalized probability law uses the weight $e^{-\gamma A}$ relative to the Gaussian. The weight is nonconstant, since conditional variation of a single spatial Fourier mode produces a quartic with a positive fourth-degree coefficient (DS-B98o, DS-B98t).

## Refinement in four dimensions

<!-- CLAIMS: C-003 -->
For an odd mesh $n$ and spacing $h=\beta/n$, use the nearest-neighbor lattice symbols $\lambda_{h,\mathrm{sp}}(\mathbf k)$ and $\lambda_h(k_0,\mathbf k)$ in the spatial and Euclidean directions. They are $4h^{-2}$ times the sums of $\sin^2(hk_i/2)$ over three or four respective components. Normalize Fourier coordinates in volume $\mathcal V=\beta^4$ and assign common real Gaussian modes at successive meshes. The heat-smoothed field $Y_h$ takes its lattice value throughout each cell so that $A_h=\int |Y_h|^4$ equals the weighted lattice sum. For a fixed mode the cell phase tends uniformly to the continuum phase, and the lattice dispersion tends to the squared momentum (DS-B98t).

<!-- CLAIMS: C-004 -->
The per-mode variance of $Y_h$ is bounded by a constant times
$$
\frac{\exp(-c\tau|\mathbf k|^2)}{k_0^2+|\mathbf k|^2},
\qquad \mathbf k\ne0 ,
$$
for a fixed $c>0$. This uses the same lower lattice sine bound in both time and space. The sum over integer $k_0$ converges for every $\mathbf k\ne0$, and the exponential makes the spatial sum finite. Dominated convergence of mode differences gives $\sup_x\mathbb E|Y_h(x)-Y(x)|^2\to0$ for $Y=H_{\tau,\mathrm{sp}}u$. Gaussian moment bounds then give fourth-mean convergence integrated over time and space. The actions converge in first mean by Hölder's inequality, and $e^{-\gamma A_h}$ converges in first mean using its bounded derivative on nonnegative arguments. Jensen's inequality gives a positive uniform lower bound for normalization. The unfiltered fields, interpreted by Fourier extension, also converge in mean square as $H^{-2}$ distributions by the $1/(k_0^2+|\mathbf k|^2)$ bound. The normalized laws therefore converge for bounded continuous observables of the unfiltered distribution fields (DS-B98o, DS-B98t).

## Reflection positivity of the temporal covariance and the tilted law

<!-- CLAIMS: C-005 -->
Let reflection be $\vartheta t=-t$ on the periodic time circle, acting by pullback on both real scalar components with no internal sign. For a spatial mode $\mathbf k\ne0$ and spectral mass $\nu$, put $\omega=(|\mathbf k|^2+\nu)^{1/2}>0$. The periodic time Green kernel at $0\le t\le\beta$ is
$$
G_\omega(t)=\frac{e^{-\omega t}+e^{-\omega(\beta-t)}}{2\omega(1-e^{-\beta\omega})}.
$$

<!-- CLAIMS: C-006 -->
It follows by summing the decaying line kernel $e^{-\omega|t|}/(2\omega)$ over period translates. At times $t_i$ in the positive half, the reflected entries $G_\omega(t_i+t_j)$ are a positive sum of the two rank-one matrices built from $e^{-\omega t_i}$ and $e^{-\omega(\beta/2-t_i)}$. Positive spectral integration and spatial summation preserve the nonnegative quadratic form. In the lattice calculation use $\omega_h^2=\lambda_{h,\mathrm{sp}}(\mathbf k)+\nu$. The periodized discrete kernel has the same two-exponential form with $\omega$ in the exponent replaced by $E=2h^{-1}\operatorname{arsinh}(h\omega/2)$ and the denominator's prefactor $2\omega$ replaced by $2\omega\sqrt{1+h^2\omega^2/4}$. The discrete recurrence on the line gives this prefactor from a source of weight $1/h$ at separation zero (DS-B98t).

<!-- CLAIMS: C-007 -->
Reflection positivity of a law means $\mathbb E[\overline{F(\vartheta u)}F(u)]\ge0$ for observables $F$ supported on the positive half. For finitely many Gaussian tests, the diagonal covariance blocks of the positive and reflected variables agree, with matrix $A_0$. The reflected cross block $B_0$ is nonnegative by the rank-one calculation. The difference $A_0-B_0$ is also nonnegative by positivity of the original joint Gaussian covariance on antisymmetric pairs. Thus those variables admit a common Gaussian part with covariance $B_0$ and independent remainders of covariance $A_0-B_0$. The reflected expectation is a mean squared conditional expectation given the common part. Approximation by finite test observables extends the inequality to bounded positive-time observables (DS-B98t).

<!-- CLAIMS: C-008 -->
The interaction weight splits as $e^{-\gamma A}=e^{-\gamma A_+}e^{-\gamma\vartheta A_+}$ since smoothing uses only spatial directions. The positive-half action is measurable in the positive-time field algebra, by approximation of its spatially smoothed time-slice values with time mollifiers supported on that half. For the algebra of positive-half lattice sites on the odd lattice, the fixed time-zero slice is included and its weight is split equally. The same covariance argument includes the endpoint. The reflected expectation under the normalized interacting law is therefore the positive Gaussian reflected expectation with $F$ multiplied by $e^{-\gamma A_+}$, divided by the positive normalization. This proves reflection positivity for the scalar pair model on the stated geometry and at fixed $\tau$ (DS-B98t).

## Numerical reference and scope

<!-- CLAIMS: C-009 -->
At $\tau=0.25$, $m=0.5$ and $N=3$ the continuum smoothed variances are approximately $0.159491276989$ and $0.423084922378$ for amplitude and phase. For a fixed spectral mode with $\omega^2=2$ on the $n=9$ lattice, the reflected test with times $(h,2h,3h)$ and coefficients $(1,-2,0.7)$ gives the positive form $0.005317848495$. Both replays compare the reflected time kernel to the direct Fourier sum. For the amplitude and phase spectra write $\ell=\log(\nu/(4m^2))$, $\beta_\nu=\sqrt{1-e^{-\ell}}$, $R_0=(-2+\beta_\nu[\ell+2\log(1+\beta_\nu)])/(8\pi^2)$, $R_\sigma=.02-.05e^{-\ell}-\beta_\nu^2R_0$, $R_\pi=.02-R_0$, $I_\sigma=\beta_\nu^3/(8\pi)$ and $I_\pi=\beta_\nu/(8\pi)$. The continuous densities in $d\ell$ are $I_j/[\pi(R_j^2+I_j^2)]$, and the phase has an atom of weight $50$ at $\nu=0$ (DS-B99q, DS-B98t).

<!-- CLAIMS: C-010 -->
This is a time-reflection-positive refinement of an additional nonlocal spatial interaction in the flat pair sector. It uses a fixed spatial frame for its smoothing. Integrating the SL2 coframes and links, solving the microscopic gap and vertex, and removing or physically identifying the spatial smoothing scale each require additional work (DS-B98t).
