# Normal-state screening of the residual dark interaction

## Assumed populations

<!-- CLAIMS: C-001 -->
Use natural units, two nonrelativistic adjoint Dirac flavors of mass $m_d$, and equal Fermi momentum $k_F$ for all three internal components of each flavor. Each component has two spin states. The unbroken Abelian charges of the components are $q_i=-1,0,+1$ per flavor. The index $i$ runs over all six flavor-component combinations. At zero temperature assume an unpaired free gas for the density response and retain the static longitudinal interaction in the random-phase approximation. Define $\alpha_d=g_d^2/(4\pi)$ for Abelian coupling $g_d$ and use rationalized units.

## Screening scale and momentum dependence

<!-- CLAIMS: C-002 -->
For each component the number density is $n_i=k_F^3/(3\pi^2)$ after summing both spin states. The nonrelativistic chemical potential measured from the rest energy is $\mu_i=k_F^2/(2m_d)$, so $\partial n_i/\partial\mu_i=m_d k_F/\pi^2$. A positive electrostatic potential shifts the single-particle energy by $g_d q_i A_0$. The long-wavelength induced charge density is $-m_D^2 A_0$, where (DS-B15)
$$
m_D^2=g_d^2\sum_i q_i^2 \frac{\partial n_i}{\partial\mu_i}
=\frac{16\alpha_d m_d k_F}{\pi}.
$$
The factor four in the charge-squared sum comes from two charged components in each of two flavors. The spin degeneracy is already included in the density derivative.

<!-- CLAIMS: C-003 -->
Let $Q$ be the magnitude of the transferred momentum and $t=Q/(2k_F)$. For shell momentum transfers $0<Q<2k_F$, the static free-gas response multiplies the long-wavelength susceptibility by $L(t)$ below. It is the three-dimensional expression derived in Mihaila (2011), Sec. IV, Eq. (4.5), normalized by its value at zero momentum. For this convention the induced source is $-m_D^2 L(t) A_0$, giving the electrostatic denominator $Q^2+m_D^2L(t)$ (DS-B15, DS-B16).
$$
L(t)=\frac12+\frac{1-t^2}{4t}\log\!\frac{1+t}{1-t},\qquad
L(0)=1,\quad L(1)=\tfrac12 .
$$
An elementary primitive for the static radial integral $\int_0^1 p\log|(t+p)/(t-p)|\,dp$ is $tp+(p^2-t^2)\log|(t+p)/(t-p)|/2$, continuous at $p=t$. Dividing the definite integral by $2t$ gives $L(t)$ (DS-B15).

## Static shell match

<!-- CLAIMS: C-004 -->
Use a massive-vector mass $m_Z$ and retain the charge-zero interaction of two adjoints in the $|P\rangle,|N\rangle$ basis, where $P$ is the symmetric pair of opposite charges and $N$ is the pair of neutral components. Use the relative $P,N$ phase in which the attractive-strength matrix has diagonal entries $a,0$ and off-diagonal entries $b=\sqrt2\,\pi\alpha_d\log(1+4k_F^2/m_Z^2)/k_F^2$. The angular average over the Fermi sphere is (DS-G12, DS-B13, DS-B16)
$$
a=8\pi\alpha_d\int_0^1\frac{t\,dt}{4k_F^2t^2+m_D^2 L(t)}.
$$
The long-wavelength-only substitution $L(t)=1$ gives $a_{\rm long}=\pi\alpha_d\log(1+4k_F^2/m_D^2)/k_F^2$. Define the attractive eigenvalue $G_+=(a+\sqrt{a^2+4b^2})/2$. If the eigenmode is projected into one constant-gap shell of half-width $\omega_c$, its gap is $d_+/\omega_c=1/\sinh[1/(N_0G_+)]$ with $N_0=m_dk_F/(2\pi^2)$ (DS-B05, DS-B13, DS-B16).

<!-- CLAIMS: C-005 -->
For $k_F=m_Z$, $m_d=5m_Z$, and $\alpha_d=0.1$, the codes give $m_D/m_Z=1.5957691216$, $m_Z^2 a=0.3263870040$, $m_Z^2a_{\rm long}=0.2966341124$, $m_Z^2G_+=0.8966339894$, and $d_+/\omega_c=0.0244858244$. The curve plots the longitudinal propagator in units of $m_Z^{-2}$ over the shell’s momentum-transfer range (DS-B15, DS-B16).

## Scope

<!-- CLAIMS: C-006 -->
The screening response uses the normal-state populations with a fixed Fermi surface and neglects polarization feedback from pairing and massive-vector modes. A paired-state conserving response, the coupled gap equations and a cosmological screening history are **NOT COMPUTED**.
