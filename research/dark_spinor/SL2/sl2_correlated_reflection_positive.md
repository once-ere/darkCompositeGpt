# A reflection-positive correlated SL2 measure in temporal gauge

## Spacelike coframes and a continuous-time reference

<!-- CLAIMS: C-001 -->
Work on $\mathbb T^4=(\mathbb R/\mathbb Z)^4$ with time $t$ and spatial coordinates $\mathbf x$. Choose an orthogonal slicing with zero shift. Its coframe is $E=\operatorname{diag}(e^l,T)$, where $l$ is real and $T$ is upper triangular with positive diagonal. Its one-forms have coefficients $E^a{}_\mu$, and with frame metric $\operatorname{diag}(1,-1,-1,-1)$ the spatial metric is $-T^\mathsf T T$. Use temporal gauge $A_0=0$ and let each spatial connection component $A_i$ have all six real coordinates of a complex traceless matrix. The three diagonal entries of $T$ are parametrized by their logarithms. Time reflection $t\mapsto-t$ acts on the remaining real coordinates by pullback as even fields. The coframe chart and temporal component restriction are part of the model, on a chosen trivialization (DS-G99j).

<!-- CLAIMS: C-002 -->
For every independent real coframe and connection coordinate, use a spatial Fourier series with independent real periodic Gaussian oscillators in an orthonormal real spatial basis. At spatial wave vector $k\in\mathbb Z^3$ put $\omega_k=(1+4\pi^2|k|^2)^6$. The time covariance of its oscillator at frequency $\omega>0$ is
$$
C_\omega(t)=\frac{e^{-\omega t}+e^{-\omega(1-t)}}{2\omega(1-e^{-\omega})},
\qquad 0\le t\le1.
$$
This is obtained by periodizing $e^{-\omega|t|}/(2\omega)$ and has time Fourier weights $[(2\pi n)^2+\omega^2]^{-1}$ at $n\in\mathbb Z$. Write $\mathbb E_0$ for the reference expectation (DS-G99j).

<!-- CLAIMS: C-003 -->
The variance of a mode is at most a constant times $\omega^{-1}$ for $\omega\ge1$, and its increment variance over a time difference $\delta$ is at most a constant times $\min(\omega^{-1},|\delta|)$. The Gaussian fourth moment and the increment estimate give a continuous version of each mode. To control its supremum, telescope across dyadic grids. At dyadic level $j$ the expected maximum increment is bounded by a constant times $\sqrt{1+j}\min(\omega^{-1/2},2^{-j/2})$, using the exponential moment of a centered Gaussian and at most a constant times $2^j$ increments. Splitting at $j$ of order $\log(2+\omega)$ gives a bound proportional to $(1+\log(2+\omega))^{3/2}\omega^{-1/2}$ on the expected supremum. Its sum over $k$ remains finite after the factor $1+|k|$ for one spatial derivative. Thus the fields are jointly continuous and continuously differentiable in space. The oscillator reference has increment variance asymptotic to $|t|$ at any fixed spatial mode frequency, since $C'_\omega(0+)=-1/2$ (DS-G99j).

## Nontrivial interaction and Wilson traces

<!-- CLAIMS: C-004 -->
Let $V=\int e^l\det T\,dt\,d^3\mathbf x$. The spatial curvature is $F_{ij}=\partial_i A_j-\partial_j A_i+[A_i,A_j]$. Express its two indices in the spatial coframe by $F_{ab}=\sum_{i,j}(T^{-1})^i{}_a(T^{-1})^j{}_b F_{ij}$ for $a,b\in\{1,2,3\}$. The positive spatial curvature action in the given chart is
$$
I_{\rm sp}=\int e^l\det T\sum_{a<b}\operatorname{tr}(F_{ab}^\dagger F_{ab})\,dt\,d^3\mathbf x.
$$
For $\lambda\ge0$ and $\kappa>0$ multiply the reference by $W=\exp[-\lambda V-\kappa I_{\rm sp}]$, divided by its expectation. The normalizer is positive, since $0<W\le1$ almost surely. The weight couples the two sets of fields. With $T=I$ and constant lapse $s=e^l$, the connection $A_1=b\sigma_1$, $A_2=c\sigma_3$, $A_3=0$ gives curvature action $8s b^2c^2$, whereas the zero connection gives zero. Thus the ratio between weights at two different lapses depends on the connection. The Gaussian law has positive probability in every neighborhood of these constant configurations in the norm of uniformly continuous time paths with one uniformly continuous spatial derivative. To see this, the independent constant spacetime Fourier coordinate has full Gaussian support, and the centered Gaussian remainder assigns positive mass to every neighborhood of zero. For the latter claim, cover the separable field space by countably many balls of small radius. Two independent copies both fall in one ball of positive probability, and their difference has the law of one copy times $\sqrt2$. Continuity of the density then turns the mixed ratio at constant fields into nonfactorization almost surely (DS-G99j).

<!-- CLAIMS: C-005 -->
Remove spatial Fourier truncation and approximate the time series by its Fejér means, namely convolutions with the nonnegative normalized temporal Cesàro kernels. The spatial series and its first spatial derivatives converge uniformly almost surely. The Fejér means are contractions in the uniform norm and converge uniformly on the time circle for each continuous field and spatial derivative. Hence the joint truncations converge uniformly along arbitrary joint removal. The same is true of coframes, inverses, and the spatial curvature. Grid sums converge to the two action integrals. The weights and normalized densities converge in first mean by domination by one and positivity of the normalizer (DS-G99j).

<!-- CLAIMS: C-006 -->
The spinor transport of a piecewise continuously differentiable path $c$ solves $\dot U=-\sum_i A_i(c)\dot c^i U$ with $U(0)=I$. Continuous coefficients suffice for this ordinary integral equation. Its determinant is one because each $A_i$ is traceless. All edges use the same connection, and each fixed closed-path Wilson trace is the trace of its transport. Uniform convergence of the connection implies convergence of these transports by their integral equation and exponential norm bounds. Therefore finite families of Wilson traces converge in law under the normalized interaction. This controls the unscaled traces in the temporal gauge model (DS-G99j).

## Reflection positivity

<!-- CLAIMS: C-007 -->
For $t,s\in(0,1/2)$ the reflected kernel $C_\omega(t+s)$ is positive semidefinite, as its numerator is the sum of the products $e^{-\omega t}e^{-\omega s}$ and $e^{-\omega(1/2-t)}e^{-\omega(1/2-s)}$. The nonnegative sum over independent spatial oscillator modes gives positive reflected covariance for any finite collection of linear probes from the positive half. For the characters $e^{iL}$ of real linear probes $L$, the reflected matrix is obtained by taking the entrywise exponential of their reflected covariance and multiplying by positive row and column factors. It remains positive semidefinite by the Schur product theorem and the exponential series. Linear combinations of those exponentials span a dense subspace of the positive-time Gaussian $L^2$ space by uniqueness of the Fourier transform of finite-dimensional distributions and approximation by cylinder functions. Cauchy–Schwarz extends the reflected inequality to all bounded positive-time observables (DS-G99j).

<!-- CLAIMS: C-008 -->
The two action integrals split over the half circles because they involve fields and spatial derivatives at one time. Let $W_+$ be the exponential of minus the corresponding positive-half action. The full weight is $W_+(W_+\circ\theta)$, where $\theta$ reflects time. For a bounded positive-time observable $F$, the interacting reflected form is the reference reflected form of $W_+F$, divided by a positive normalizer. It is therefore nonnegative. The cutoff-free geometry and spatial connection law are interacting and reflection positive. At $\omega=1$ and observation times $0.1,0.25$, the reflected two-by-two covariance determinant is approximately $0.020870986379529$ and the increment variance divided by $h$ at $h=0.001$ is approximately $0.998918189870$ (DS-G99j).

<!-- CLAIMS: C-009 -->
This construction uses a positive spatial curvature term, zero shift and temporal gauge. Its defined action has no temporal curvature derivative and has not included a fermion determinant. It supplies a reflection-positive continuum with finite Wilson traces in the stated sector (DS-G99j).
