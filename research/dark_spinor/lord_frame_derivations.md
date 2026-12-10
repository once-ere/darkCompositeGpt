# Lord’s frame derivations and Jacobi condition

## Product rule and bracket

<!-- CLAIMS: C-001 -->
Let $(t,x,y,z)$ be local coordinates and let $d_a=E_a{}^\mu\partial_\mu$ be four independent directional derivatives, with $a,\mu=0,1,2,3$. Let $A$ and $B$ be matrix fields and $C_0$ a constant matrix. Each $d_a$ acts on matrix entries. Ordinary partial differentiation in the stated order gives Lord’s Eq. (4-6)
$$
d_a(AB)=(d_a A)B+A(d_aB),\qquad d_aC_0=0 .
$$
The identity holds for a noncommuting matrix product because differentiation acts before multiplying the unchanged factor in its original place. Both exact checks use such matrices (L-D39).

<!-- CLAIMS: C-002 -->
Write $[d_a,d_b]=d_a d_b-d_b d_a=X_{ab}{}^c d_c$ as in (4-7), with $X_{ab}{}^c$ the frame bracket coefficients. Applying both derivatives to a scalar function cancels its second derivatives because coordinate partials commute. If $E^{-1}$ is the inverse frame array, the remaining coefficient is
$$
X_{ab}{}^c=(d_a E_b{}^\mu-d_b E_a{}^\mu)(E^{-1})_\mu{}^c .
$$
The earlier noncoordinate witness and the new variable diagonal examples verify the bracket and its coefficients (L-D16, L-D40).

## Cyclic identity and nonzero witness

<!-- CLAIMS: C-003 -->
For any smooth scalar $f$, the commutator $[d_a,f d_e]$ equals $(d_a f)d_e+f[d_a,d_e]$. Use $f=X_{bc}{}^e$ and the cyclic Jacobi identity for the operator bracket. Comparing coefficients of $d_f$ gives (4-7a), with $f$ now an output frame index and the sum over the three cycles of $(a,b,c)$ (L-D40).
$$
\sum_{\rm cyc(a,b,c)}
\left(d_a X_{bc}{}^f+ X_{bc}{}^e X_{ae}{}^f\right)=0 .
$$

<!-- CLAIMS: C-004 -->
In the Wolfram example $d_0=\partial_t$, $d_1=(1+t)\partial_x$, $d_2=(2+x)\partial_y$, and $d_3=(3+y)\partial_z$ on a patch with nonzero frame factors. The bracket coefficients include $X_{01}{}^1=1/(1+t)$ and $X_{12}{}^2=(1+t)/(2+x)$. In the $(0,1,2)$ cycle with output 2, the derivative contribution is $+1/(2+x)$ and the quadratic contribution is $-1/(2+x)$. Both terms are nonzero and their sum vanishes in the two independent frame witnesses (L-D40).
