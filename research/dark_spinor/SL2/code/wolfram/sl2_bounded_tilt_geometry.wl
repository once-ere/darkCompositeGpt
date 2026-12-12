(* Independent special-function and radial integral checks. *)
coframe[d_, r_] := GammaRegularized[8,0,d r^2/2];
(* Integrate the compact rapidity range directly. The scaled Haar
   normalization is integrated in y=epsilon cosh(r), before returning
   the probability. This is independent of Rust's square-root map. *)
haarNorm[e_] := NIntegrate[Exp[-y] Sqrt[y^2-e^2],{y,e,1+e,Infinity},
  WorkingPrecision->28,AccuracyGoal->20];
link[e_,r_] := e^2 NIntegrate[Exp[-e Cosh[x]] Sinh[x]^2,{x,0,r},
  WorkingPrecision->28,AccuracyGoal->20]/haarNorm[e];
coef = (1/2)^8 (Sinh[2]/4-1/2)/8!;
Print["Leading joint coefficient = ",N[coef,14]];
Do[With[{p=N[coframe[e,1],21],q=link[e,1]},
  Print["delta=epsilon=",e,", coframe=",N[p,14],", link=",N[q,14],
   ", joint coefficient=",N[p q/e^10,14]]],{e,{1/4,1/8,1/32,1/1000}}];
