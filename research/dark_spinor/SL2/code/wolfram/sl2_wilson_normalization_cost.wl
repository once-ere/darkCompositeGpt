(* Evaluate the radial ratio after integration by parts. *)
eta[eps_] := BesselK[0, eps]/BesselK[1, eps];
(* Independently integrate the conditional moment over a uniform
   squared projection for representative Cartan coordinates. *)
Do[
 e = FullSimplify[Integrate[1/(Exp[-r] + j (Exp[r] - Exp[-r])), {j, 0, 1}],
   Assumptions -> r > 0];
 If[!TrueQ[FullSimplify[(e == r/Sinh[r]) /. r -> test]], Exit[1]];
 , {test, {1/2, 1, 2}}];
Do[
 e = eta[eps];
 Print["eps=", eps, ": inverse moment=", N[e, 16],
  "; plaquette bound=", N[36 e^4, 14],
  "; asymptotic ratio=", N[e/(eps Log[1/eps]), 12]];
 , {eps, {1/10, 1/100, 1/1000, 1/10000}}];
