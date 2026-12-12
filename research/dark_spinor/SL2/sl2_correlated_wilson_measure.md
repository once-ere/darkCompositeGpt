# An interacting four-dimensional measure with correlated SL2 transports

## Choosing variables on spacelike geometry

<!-- CLAIMS: C-001 -->
Work on the unit torus $\mathbb T^4=(\mathbb R/\mathbb Z)^4$ in a fixed global spin frame. Let $\eta=\operatorname{diag}(1,-1,-1,-1)$ be the frame metric. A coframe $E=(E^a{}_\mu)$ represents the one-forms $E^a{}_\mu dx^\mu$, with frame index $a$ and coordinate index $\mu$. Use the following time-aligned triangular representative (DS-G99a).
$$
E=\begin{pmatrix}s & u^\mathsf T T\\0&T\end{pmatrix},\qquad
s=e^l,\qquad u=\frac{z}{\sqrt{1+|z|^2}}.
$$

<!-- CLAIMS: C-002 -->
Here $l$ is real, $z\in\mathbb R^3$, and $T$ is a real upper triangular three-by-three matrix with positive diagonal. Its six real coordinates are the three logarithms of its diagonal entries and the three entries strictly above the diagonal. The coordinate time column is future timelike, $\det E=s\det T>0$, and the negative of the spatial block of $E^\mathsf T\eta E$ is $T^\mathsf T(I-u u^\mathsf T)T>0$. Conversely, after aligning a future timelike first column with the time axis, any spatial block of positive determinant has a unique factorization as a proper rotation times such a triangular matrix, by Gram–Schmidt with positive diagonal. The spacelike condition then gives $|u|<1$, and $z=u/\sqrt{1-|u|^2}$ recovers the unconstrained coordinates. This gives a pointwise chart modulo proper orthochronous Lorentz frame transformations, in the chosen coordinates (DS-G99a).

<!-- CLAIMS: C-003 -->
Use all four components $A_\mu$ of a connection one-form $A=A_\mu dx^\mu$ in this coframe gauge, with values in $\mathfrak{sl}(2,\mathbb C)$, the real six-dimensional vector space of complex traceless two-by-two matrices. A spin-frame change $g:\mathbb T^4\to\mathrm{SL}(2,\mathbb C)$ sends $A$ to $gAg^{-1}-dg\,g^{-1}$. The correlated reference below is placed on the chosen coframe representative and the connection in that frame. The construction uses the global spin-gauge orbits meeting this chart. An aligning Lorentz rotation of a general coframe need not lift to a global spin transformation on the torus. The claim about spin frames therefore concerns globally defined spin transformations only. The central change of sign of a continuous spin lift is constant on the connected torus and leaves the connection representative unchanged. This construction makes no density assignment to the frame orbit itself (DS-G99a).

## Continuum probability law

<!-- CLAIMS: C-004 -->
For the ten real coframe coordinates and the twenty-four real connection components in a fixed basis of $\mathfrak{sl}(2,\mathbb C)$, use independent centered real Gaussian Fourier series. In an orthonormal real Fourier basis on the unit torus, each coordinate at wave vector $k\in\mathbb Z^4$ has variance $(1+4\pi^2|k|^2)^{-8}$. The expected absolute coefficient is bounded by its standard deviation. Summing expectations of absolute coefficients weighted by $(1+|k|)^2$ is finite in four dimensions. The reference fields and their derivatives up to order two thus converge almost surely absolutely and uniformly. Write $\mathbb P_0$ for this reference law and $\mathbb E_0$ for its expectation (DS-G99a).

<!-- CLAIMS: C-005 -->
Define the curvature by $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu]$, where the bracket is the matrix commutator. Let $e_a^\mu=(E^{-1})^\mu{}_a$ and $F_{ab}=\sum_{\mu,\nu}e_a^\mu e_b^\nu F_{\mu\nu}$. Use the positive curvature action $\mathcal I$ in this coframe gauge and the volume $V$ (DS-G99a).
$$
\mathcal I=\int_{\mathbb T^4}\det E\sum_{a<b}\operatorname{tr}(F_{ab}^{\dagger}F_{ab})\,d^4x,\qquad
V=\int_{\mathbb T^4}\det E\,d^4x .
$$

<!-- CLAIMS: C-006 -->
For $\lambda\ge0$ and $\kappa>0$, let $W=\exp[-\lambda V-\kappa\mathcal I]$, $Z=\mathbb E_0 W$, and $d\mathbb P=Z^{-1}W\,d\mathbb P_0$. This is a probability measure because $0<W\le1$ almost surely. The Euclidean matrix norm in $\mathcal I$ is evaluated in the canonical coframe gauge specified above. Using the representative for each spin orbit that meets the chart makes this an observable of that gauge-fixed geometry, with the time direction and coordinate chart explicitly chosen. The reference variances and the positive action are model choices (DS-G99a).

<!-- CLAIMS: C-007 -->
Truncate all four Fourier directions at $\max_\mu |k_\mu|\le M$ and sample the coframe and curvature action on the periodic grid of spacing $h=1/n$. Put $V_{M,h}$ and $\mathcal I_{M,h}$ equal to the sums of their respective integrands times $h^4$. The truncated coframes, inverses, and connections converge uniformly almost surely, including the derivatives used for the curvature. The integrands converge uniformly to continuous functions, so their grid sums converge along every sequence $M,n\to\infty$. The weights converge in $L^1(\mathbb P_0)$ by domination by one, and their normalizers tend to $Z>0$. The normalized weights converge in $L^1$ on the common Gaussian probability space. The truncated joint fields consequently converge in law in the continuously differentiable topology, by applying that convergence and bounded convergence to every bounded continuous test (DS-G99a).

<!-- CLAIMS: C-008 -->
The weight genuinely couples the geometry and connection. For a constant coframe with $T=I$, $z=0$, and lapse $s$, consider the two constant connection fields $A=0$ and $A_1=b\sigma_1,\ A_2=c\sigma_3,\ A_0=A_3=0$, where $\sigma_1,\sigma_3$ are Pauli matrices. The curvature action in the latter case is $8s b^2c^2$, and it is zero in the former. The ratio of weights at lapses 2 and 1 therefore depends on which connection is present. The volume term cancels from the mixed ratio $W(2,A)W(1,0)/[W(2,0)W(1,A)]$. This dependence rules out factorization of the density almost surely. The reference has positive probability in every sufficiently small continuously differentiable neighborhood of these constant fields: finitely many Fourier coordinates have positive densities and the independent tail can be made arbitrarily small with positive probability. A factorization would give mixed ratio one almost surely under independent reference draws, contradicting continuity on these neighborhoods (DS-G99a).

## Wilson traces after four-dimensional refinement

<!-- CLAIMS: C-009 -->
For a piecewise continuously differentiable path $c:[0,1]\to\mathbb T^4$, its spinor transport is the matrix $U(1)$ solving $\dot U(t)=-\sum_\mu A_\mu(c(t))\dot c^\mu(t)U(t)$ with $U(0)=I$. Tracelessness preserves determinant one, reversal gives the inverse, and composition concatenates paths. A globally defined spin-frame change $g$ multiplies the transport by $g$ at the destination and by $g^{-1}$ at the source. For a closed path the trace of its transport, called the Wilson trace, is invariant because the two changes act by conjugation (DS-G99a).

<!-- CLAIMS: C-010 -->
At finite mesh take each link to be the transport of the truncated field along its full edge. This defines the joint link law as the image of the field law under the simultaneous edge-transport map. Parallel adjacent links use the same random Fourier coefficients. Their deviations from the identity divided by the edge length converge jointly to the same $-A_\mu(x)$ at a common limiting base point $x$. That random matrix is nondegenerate under the positive tilted law, which is equivalent to the Gaussian reference. Independence along any refining subsequence would force the limiting joint law to be the product of its marginal laws, rather than the law supported on the diagonal. On fixed paths, uniform convergence of the connection implies convergence of transports by the integral equation of the transport and its exponential norm bound. The same holds on coordinate rectangles with endpoints converging to fixed endpoints, by splitting into the four straight segments. Together with convergence of weights this gives convergence of bounded continuous probes of any finite family of such Wilson traces. Each limiting holonomy has determinant one. For shrinking elementary squares, expand the link integral relative to the connection at the base point. The first-order contributions cancel around the square, giving a holonomy $P_h=I+O(h^2)$ almost surely, with a uniform bound along refinement from the continuously differentiable norm. Since $\det P_h=1$, the identity $\operatorname{tr}P_h-2=-\det(P_h-I)$ gives trace $2+O(h^4)$ (DS-G99a).

<!-- CLAIMS: C-011 -->
In the constant two-boost example the square Wilson trace is $2-4\sinh^2(bh)\sinh^2(ch)$, as follows by multiplying the four exponentials and their inverses. With $b=0.8$, $c=1.1$, and $h=1/4$ its value is approximately $1.987425560481$, so fixed-size traces can distinguish connections. The same constants at $\kappa=0.3$ give log mixed density ratio $-1.85856$. The Rust and Wolfram checks obtain these values by direct matrix calculations (DS-G99a).

<!-- CLAIMS: C-012 -->
This establishes a coupled interacting continuum probability law and finite Wilson traces for a twice continuously differentiable correlated connection on the stated spacelike coframe sector. It uses all twenty-four real connection coefficients in the coframe frame. Its high-derivative reference, positive curvature norm, and chart choice are explicit. Equivalence to the microscopic Einstein–Cartan link integral, reflection positivity, and the interacting spinor equations remain open for this law (DS-G99a).
