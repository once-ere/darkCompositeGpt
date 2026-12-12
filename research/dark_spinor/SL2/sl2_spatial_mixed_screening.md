# Spatial quartic feedback into mixed transverse screening

## Infinite-volume coefficient and normalization

<!-- CLAIMS: C-001 -->
Use the flat Euclidean reference with fermion mass $m>0$, component count $N$ and unit vector charge. For $j=\sigma,\pi,T$ let $D_j(s)=\int d\mu_j(\nu)/(s+\nu)$ be the amplitude, phase and transverse vector scalar covariances per spectral reference, with finite positive total masses $S_j=\int d\mu_j$. The boson covariance in the large-component counting is $D_j(s)/N$. The amplitude measure has threshold $4m^2$, and the phase and vector may have a massless atom. Let $\tau>0$ be spatial heat time in a chosen flat frame (DS-B99q, DS-B98u, DS-B98w).

<!-- CLAIMS: C-002 -->
Use the first quartic-coupling derivative of the amplitude covariance from the spatially filtered pair law. For this calculation take its infinite-volume Gaussian coefficient by evaluating the smoothed variances $v_j$ with continuous momentum. If $r$ denotes spatial momentum length, the free temporal integral gives
$$
v_j=\frac1{4\pi^2N}\int_0^\infty r^2 e^{-2\tau r^2}
     \left[\int\frac{d\mu_j(\nu)}{\sqrt{r^2+\nu}}\right]dr ,
\qquad
\dot c_\sigma(L)=-\big[D_\sigma(|L|^2)/N\big]^2
e^{-2\tau|\mathbf L|^2}(12v_\sigma+4v_\pi).
$$

<!-- CLAIMS: C-003 -->
The temporal integral is $\int dp_4/(2\pi)(p_4^2+r^2+\nu)^{-1}=1/(2\sqrt{r^2+\nu})$. The bound $S_j/r$ on the bracket gives integrability at small spatial momentum even for the phase atom. The heat factor gives integrability at large momentum. This calculation uses only the infinite-volume Gaussian derivative of the amplitude line. It does not use an interacting infinite-volume phase derivative, which would need separate infrared control (DS-B98u, DS-B98w).

## Mixed diagram and sign

<!-- CLAIMS: C-004 -->
Let $T(Q,K)$ denote the real amplitude–vector–vector triangle per fermion component with vector momenta $Q,K$ and amplitude momentum $-Q-K$. The original triangle is obtained by differentiating the parity-even fermion determinant with the common mass regulator. It obeys $Q^\mathsf T T=0$ and $TK=0$ and is smooth at finite momenta because $m>0$. Write $P_Q=I-QQ^\mathsf T/|Q|^2$ for the orthogonal projection onto the three directions perpendicular to a nonzero $Q$. With a similar definition for $P_K$, the averaged transverse projection of the derivative of the mixed diagram's contribution to the inverse vector covariance **per fermion component** is
$$
\dot{\cal K}_T(Q)=
-\int\frac{d^4K}{(2\pi)^4}\,
   \dot c_\sigma(Q+K)D_T(|K|^2)
   \frac{\operatorname{tr}[P_Q T(Q,K)P_K T(Q,K)^\mathsf T]}{3}.
$$

<!-- CLAIMS: C-005 -->
The corresponding matrix integrand replaces the trace divided by three with $P_Q T P_K T^\mathsf T P_Q$. The chosen heat kernel distinguishes time from space, so a general $Q$ need not have a common transverse eigenvalue. For purely temporal $Q$, the three transverse spatial directions are equivalent by spatial rotations. To track the normalization, each triangle from the full determinant contributes $N T$. The internal vector line is $D_T/N$ and the changed amplitude line is $\dot c_\sigma$. Dividing the resulting inverse by $N$ gives the displayed expression. The negative sign is the second variation of the logarithm of the Gaussian fluctuation determinant with one off-diagonal amplitude–vector Hessian at each end. The two orderings of the blocks cancel the factor one half. The traced projection is a sum of squares. Because $\dot c_\sigma<0$, the derivative is nonnegative. At $Q\ne0$ it is strictly positive since the triangle has a nonzero transverse entry at $K=-Q$ and is continuous nearby (DS-B98e, DS-B98f, DS-B98w).

## Removing the loop cutoff

<!-- CLAIMS: C-006 -->
The amplitude derivative is bounded at every finite momentum including $Q+K=0$, since $\mu_\sigma$ has a positive threshold. Near $K=0$ the only possible singular factor is $D_T(|K|^2)\le S_T/|K|^2$, integrable in four dimensions. At fixed $Q$, the triangle satisfies $|T(Q,K)|\le C_Q(1+\log |K|)/|K|$ for sufficiently large $|K|$. This bound follows by subtracting the zero-transfer parameter integrand and using the elementary endpoint Feynman-parameter integral. The new amplitude derivative is $O(|K|^{-4})$ uniformly in direction as $|K|\to\infty$, since the heat factor is at most one and the derivative has two amplitude propagators. Together with $D_T=O(|K|^{-2})$, the bound on the radial integrand is $O((1+\log |K|)^2/|K|^5)$. Thus the contribution is absolutely convergent at every finite Euclidean four-transfer in the chosen frame. At $Q=0$ its value is zero by continuous extension. For a proof near zero, the massive-parameter estimate for $T$ carries an additional factor $|Q|$ on bounded sets of $Q$ (DS-B98e, DS-B98f, DS-B98w).

## Numerical temporal transfer

<!-- CLAIMS: C-007 -->
For $Q=q e_4$, choose $K=k(\sin\theta\,e_1+\cos\theta\,e_4)$, using rotation symmetry of the flat spatial integrations. The rotation-integrated measure is $k^3\sin^2\theta\,dk\,d\theta/(4\pi^3)$. The transverse matrix contraction divided by three is $(T_{11}^2+T_{14}^2+2T_{22}^2)/3$. For $m=0.5$, $N=3$, $\tau=0.25$ the smoothed variances are approximately $0.174012833778$ and $0.520932242767$. The full inverse-screening derivatives per component at $q=1,2$ are approximately $0.006755004892$ and $0.011104913963$. Independent Wolfram integration of the radial region $k<2$ verifies the corresponding Rust partial integrals $0.0050491156$ and $0.0050686026$. The full values are computed in Rust with radial refinement (DS-B98f, DS-B98w).

<!-- CLAIMS: C-008 -->
For replay set $m=0.5$, so $4m^2=1$, and write $\ell=\log(\nu/(4m^2))$, $\beta=\sqrt{1-e^{-\ell}}$, $L_0=\ell+2\log(1+\beta)$, $v=\beta-\beta^3/3$, and $R_0=(-2+\beta L_0)/(8\pi^2)$. The continuous densities are $I_j/[\pi(R_j^2+I_j^2)]$ in $d\ell$, where $(R_\sigma,R_\pi,R_T)=(.02-.05e^{-\ell}-\beta^2R_0,.02-R_0,.01-[-16/9+2\beta^2/3+v L_0]/(8\pi^2))$ and $(I_\sigma,I_\pi,I_T)=(\beta^3,\beta,v)/(8\pi)$. Phase and vector atoms at zero have weights $50$ and $100$. This calculation uses one particular amplitude-line feedback contribution with the vector line and the triangle fixed. Other screening diagrams and the return of the newly computed response into the microscopic gap and vertex are left open (DS-B99q, DS-B98u, DS-B98w).
