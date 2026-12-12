(* Independent spectral moments and reduced zero-heat fixed-point check. *)
density[u_?NumericQ, channel_] := Module[{ell, e, beta, re0, re, im},
  ell = (u/(1-u))^2; e = If[ell > 120, 0, Exp[-ell]];
  beta = Sqrt[1-e]; re0 = (-2 + beta (ell+2 Log[1+beta]))/(8 Pi^2);
  re = If[channel == 1, 1/50-e/20-beta^2 re0, 1/50-re0];
  im = If[channel == 1, beta^3, beta]/(8 Pi);
  2 u im/((1-u)^3 Pi (re^2+im^2))];
sa = NIntegrate[density[u, 1], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
sp = 50 + NIntegrate[density[u, 2], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
totals={sa,sp};
coef=3/totals;
upper=totals/(48 Pi^2);
gamma=1/100;
rBound=gamma Max[totals]^2 (1-Log[2])/(9 Pi^2);
Print["Contraction upper bound: ",N[rBound,14]];
If[rBound>=1,Exit[1]];
enhance[w_] := {12 w[[1]]+4 w[[2]],12 w[[2]]+4 w[[1]]};
(* The spatial shell remains after analytically integrating the
   rational zero-heat temporal propagator at each Hartree step. *)
single[b_,a_] := NIntegrate[r^2 Exp[-2 r^2]/Sqrt[a r^2+gamma b (Exp[-2 r^2]-1+2 r^2)],
   {r,0,1,4,Infinity},WorkingPrecision->23,AccuracyGoal->17]/(4 Pi^2 Sqrt[a]);
step[w_] := MapThread[single,{enhance[w],coef}];
answer=FixedPoint[step,upper,40,SameTest->(Max[Abs[#1-#2]]<10^-13&)];
Print["Zero-heat scaled Hartree fixed point = ",N[answer,14]];
If[Max[Abs[answer-{.128717678476,.178805603424}]]>10^-10,Exit[1]];
