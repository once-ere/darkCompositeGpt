# Massive exchange in a projected pairing shell

## Inputs and projection

<!-- CLAIMS: C-001 -->
This calculation explores the spin-singlet channel of two opposite-intrinsic-parity dark species under a specific shell approximation. Both species are taken to have the same mass $m_d$ and the same Fermi momentum $k_F$. The spin-singlet, parity-odd projection for that choice is DS-G14. Restrict the internal two-particle trial channel to the compact adjoint singlet $|s\rangle=(|11\rangle+|22\rangle+|33\rangle)/\sqrt3$. This is a projection assumption. The full charge-zero channel mixes this singlet with another state once the vector masses differ (DS-G12).

<!-- CLAIMS: C-002 -->
Take a static massive-vector exchange kernel with transfer magnitude $q$. Its projected matrix element is $-4\pi(4\alpha_d/3)/(q^2+m_Z^2)$, where $\alpha_d=g_d^2/(4\pi)$ and $m_Z>0$ is the mediator mass. The factor $4/3$ is the magnitude of the summed broken-generator singlet factor (DS-G03). The calculation uses only the massive exchange term. It needs additional screening input and a matrix-valued kernel to treat the residual massless interaction and channel mixing.

## Matched strength

<!-- CLAIMS: C-003 -->
For two momenta on the Fermi sphere separated by angle $\theta$, let $u=\cos\theta$. Then $q^2=2k_F^2(1-u)$. Define the partial-wave convention by averaging over $-1\leq u\leq1$ with weight $1/2$. The positive strength $G_s$ is minus this $S$-wave average. Integrating the rational function gives (DS-B04)
$$
G_s=\frac12\int_{-1}^{1}
    \frac{16\pi\alpha_d/3}{m_Z^2+2k_F^2(1-u)}\,du
=\frac{4\pi\alpha_d}{3k_F^2}\log(1+4k_F^2/m_Z^2).
$$
Its contact limit as $k_F$ tends to zero is $16\pi\alpha_d/(3m_Z^2)$ (DS-B04). This normalization leaves $G_s$ with inverse-energy-squared units in natural units.

## Assumed constant-gap shell

<!-- CLAIMS: C-004 -->
Use the density of states $N_0=m_d k_F/(2\pi^2)$ for one paired branch of a nonrelativistic dispersion and set $\lambda=N_0G_s$. Let $\omega_c>0$ be the half-width of the shell and let $x=|\Delta|/\omega_c$. In this reduction, $G_s$ and the density of states are held fixed across the shell. At zero temperature the reduced grand potential relative to the unpaired solution, in units of $N_0\omega_c^2$, is
$$
f(x)=\frac{x^2}{\lambda}-\left(\sqrt{1+x^2}-1+x^2\operatorname{arsinh}(1/x)\right).
$$
Differentiating for $x>0$ gives $f'(x)=2x[1/\lambda-\operatorname{arsinh}(1/x)]$. At the nonzero stationary point $x=1/\sinh(1/\lambda)$, the energy difference becomes $1-\sqrt{1+x^2}$. The implementations check the gap equation and negative energy (DS-B05).

<!-- CLAIMS: C-005 -->
For the illustrative inputs $\alpha_d=0.1$, $k_F=m_Z$, $m_d=5m_Z$, and $\omega_c=0.02m_Z$, the three implementations agree. They give $m_Z^2 G_s=0.674159776282$, $\lambda=0.170766666242$, $|\Delta|/\omega_c=0.005725711710$, and $|\Delta|/m_Z=0.000114514234$. The scaled energy difference is $-0.000016391753$ (DS-B04, DS-B05).

## Scope

<!-- CLAIMS: C-006 -->
The shell matching derives one input from the projected massive kernel. The constant gap, one-channel projection, assumed occupation and dispersion, and cutoff remain choices of this calculation. The benchmark does not determine an absolute dark particle mass or select a cosmological state. A self-consistent treatment of channel mixing, massless exchange, and collective excitations is **NOT COMPUTED**.
