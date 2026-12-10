# Lord’s sourced curvature and Ricci convention

## Torsion-free conventions

<!-- CLAIMS: C-001 -->
Use a torsion-free metric connection $\nabla$ with metric $g_{\mu\nu}$, inverse $g^{\mu\nu}$, and spacetime labels $\mu,\nu,\rho,\sigma,\lambda$ from 0 to 3. The project upper-vector convention is $[\nabla_\mu,\nabla_\nu]v^\rho=R_{\rm P}{}^\rho{}_{\sigma\mu\nu}v^\sigma$. Lord’s lower-vector commutator defines $R^{\rm L}_{\mu\nu\rho}{}^\sigma$ by its action on a covector. Lower the final label to define $\mathcal R^{\rm L}_{\mu\nu\rho\sigma}$. For a torsion-free metric connection the all-lowered tensor equals the project Riemann tensor in the same four-slot order, since the covector curvature is the negative dual of the upper-vector curvature and the metric tensor has pair exchange symmetry. The Ricci contractions are different (L-D30, L-D53).
$$
R^{\rm L}_{\mu\nu}=g^{\rho\sigma}\mathcal R^{\rm L}_{\rho\mu\nu\sigma},
\qquad
R^{\rm P}_{\mu\nu}=g^{\rho\sigma}\mathcal R^{\rm L}_{\rho\mu\sigma\nu}
=-R^{\rm L}_{\mu\nu}.
$$

## Corrected source insertion, Eq. (5-21)

<!-- CLAIMS: C-002 -->
Write $q_{\rm L}\ne0$ for Lord’s coupling, $j_{\mu\nu}$ for his symmetric source tensor, and $j=g^{\mu\nu}j_{\mu\nu}$ for its trace. For a symmetric tensor $s_{\mu\nu}$ define the four-slot product
$$
K(g,s)_{\mu\nu\rho\sigma}
=g_{\mu\rho}s_{\nu\sigma}-g_{\nu\rho}s_{\mu\sigma}
 +g_{\nu\sigma}s_{\mu\rho}-g_{\mu\sigma}s_{\nu\rho}.
$$
Lord’s rescaled curvature is $B_{\mu\nu\rho\sigma}=2\mathcal R^{\rm L}_{\mu\nu\rho\sigma}/q_{\rm L}$. The checked sourced ansatz uses $B=A+q_{\rm L}K(g,j)$, where $A$ has Weyl symmetries and zero Ricci trace. In (5-21) the final term prints $-g_{\nu\sigma}j_{\nu\rho}$. The corrected $-g_{\mu\sigma}j_{\nu\rho}$ supplies its free $\mu$ label and restores antisymmetry in $\rho,\sigma$. Taking the Ricci trace now yields $g^{\rho\sigma}B_{\rho\mu\nu\sigma}=-q_{\rm L}(2j_{\mu\nu}+g_{\mu\nu}j)$ as in (5-22) (L-D52).

<!-- CLAIMS: C-003 -->
In four dimensions $R^{\rm L}_{\mu\nu}=-q_{\rm L}^2(j_{\mu\nu}+\tfrac12g_{\mu\nu}j)$ and $R_{\rm L}=g^{\mu\nu}R^{\rm L}_{\mu\nu}=-3q_{\rm L}^2j$. Define $G^{\rm L}_{\mu\nu}=R^{\rm L}_{\mu\nu}-g_{\mu\nu}R_{\rm L}/2$. Thus $G^{\rm L}_{\mu\nu}=-q_{\rm L}^2(j_{\mu\nu}-g_{\mu\nu}j)$. In the project convention $G^{\rm P}_{\mu\nu}=-G^{\rm L}_{\mu\nu}$. Matching the project equation $G^{\rm P}_{\mu\nu}=8\pi G_N T_{\mu\nu}$ for Newton’s constant $G_N$ and selected source $T_{\mu\nu}$ would use $q_{\rm L}^2(j_{\mu\nu}-g_{\mu\nu}j)=8\pi G_N T_{\mu\nu}$. This is the normalization of the proposed identification, and a renormalized quantum expectation of $T_{\mu\nu}$ is **NOT COMPUTED** (L-D53).

## Differential identity and Weyl subtraction

<!-- CLAIMS: C-004 -->
The contracted Bianchi identity in Lord’s convention is $\nabla^\mu\mathcal R^{\rm L}_{\mu\nu\rho\sigma}=\nabla_\sigma R^{\rm L}_{\rho\nu}-\nabla_\rho R^{\rm L}_{\sigma\nu}$. The Einstein tensor divergence gives $\nabla^\mu j_{\mu\nu}=\partial_\nu j$. Using this condition and differentiating the corrected $K(g,j)$ yields $\nabla^\mu A_{\mu\nu\rho\sigma}=q_{\rm L}(\nabla_\rho j_{\sigma\nu}-\nabla_\sigma j_{\rho\nu})$. These are the scoped checks of (5-25)–(5-27) (L-D54, L-D55).

<!-- CLAIMS: C-005 -->
Solving the trace equations for $j_{\mu\nu}$ and substituting into $A=B-q_{\rm L}K(g,j)$ gives $A=2C_{\rm Weyl}/q_{\rm L}$ with
$$
(C_{\rm Weyl})_{\mu\nu\rho\sigma}=
\mathcal R^{\rm L}_{\mu\nu\rho\sigma}
+\tfrac12 K(g,R^{\rm L}_{\alpha\beta})_{\mu\nu\rho\sigma}
-\tfrac16 R_{\rm L}(g_{\mu\rho}g_{\nu\sigma}-g_{\mu\sigma}g_{\nu\rho}).
$$
Here the second argument denotes the Lord Ricci tensor. This reproduces the Weyl subtraction in (5-28)–(5-29) after correcting (5-21) (L-D53).
