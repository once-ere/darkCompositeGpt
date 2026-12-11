# Revision 2 nonlinear plane-wave pairing

<!-- CLAIMS: C-001 -->
The benchmark assumes two opposite-intrinsic-parity species, a symmetric shell with constant density of states $N_0$, zero temperature, and fixed mean chemical potential and half-mismatch $h$. Write $d=\Delta/\Delta_0$, $u=v_F|Q|/(2\Delta_0)$, $b=h/\Delta_0$, $s_0=\Delta_0/\omega_c$, and $A=1/\lambda=3\pi/\log 5$. Here $\Delta_0=\omega_c/\sinh A$ is the balanced gap and $\omega_c$ is the energy cutoff. The restricted pair field is $\Delta\exp(iQz)$. The energies below use the same normal-state reference and units $N_0\Delta_0^2$.

<!-- CLAIMS: C-002 -->
In the unclipped regime $s_0(b+u)<1$, the angular mismatch is $b-uy$ with $y\in[-1,1]$. After subtracting the normal-state energy, the reduced grand potential is
$$
e(d,u;b)
=d^2\left[A-\operatorname{asinh}\frac{1}{s_0d}
-\frac{1}{1+\sqrt{1+s_0^2d^2}}\right]
+b^2+\frac{u^2}{3}
-\frac12\int_{-1}^1 W(|b-uy|,d)\,dy .
$$
For $B>d$, $W(B,d)=B r-d^2\operatorname{asinh}(r/d)$ with $r=\sqrt{B^2-d^2}$. Otherwise $W=0$. The normal reference follows by extending $W(B,0)=B^2$ and taking $e(0,u;b)=0$. At $u=0$, the same expression evaluates the uniform trial. Rust integrates $W$ using a primitive, and Python directly integrates the angular integrand around the blocked interval (DS-B32, DS-B33).

<!-- CLAIMS: C-003 -->
The common energy of the balanced-gap uniform branch and the finite-amplitude plane wave is approximately $-0.00191414$ at $b=0.70574908$, with plane-wave gap $d=0.242339$ and Doppler shift $u=0.906238$. At $b=0.73$ the plane-wave trial has $d=0.174021$ and $u=0.907044$. Its energy is approximately $-0.000503074$, below both the fully gapped uniform trial and the normal reference. These are comparisons of the specified trial fields. The standing wave and more general spatial configurations remain NOT COMPUTED in this benchmark (DS-B32, DS-B33).

<!-- CLAIMS: C-004 -->
Rust locates the finite-amplitude branch in $0\le d\le0.65$, $0.45\le u\le1.45$. At $b=0.73$ it also tests $0\le d\le1.05$, $0\le u\le2$ and compares 56 and 112 grid subdivisions per axis. Both resolutions yield plane-wave energies within $3\times10^{-12}$. The initial crossing bracket is $0.700<b<0.725$. The figure compares the bounded plane-wave search, the uniform balanced-gap branch, and the normal reference near the crossing. It is stored as `figures/mixed_pair_nonlinear_curve.pdf`. A finite-amplitude uniform-to-plane-wave energy crossing and the linear normal onset describe different conditions (DS-B31, DS-B32, DS-B33).
