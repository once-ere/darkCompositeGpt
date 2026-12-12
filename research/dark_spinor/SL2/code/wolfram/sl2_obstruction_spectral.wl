(* Independently derive the subtracted two-mass dispersion formula numerically. *)
density[u_?NumericQ, channel_] := Module[{ell, e, beta, re0, re, im},
  ell = (u/(1-u))^2; e = If[ell > 120, 0, Exp[-ell]];
  beta = Sqrt[1-e]; re0 = (-2 + beta (ell+2 Log[1+beta]))/(8 Pi^2);
  re = If[channel == 1, 1/50-e/20-beta^2 re0, 1/50-re0];
  im = If[channel == 1, beta^3, beta]/(8 Pi);
  2 u im/((1-u)^3 Pi (re^2+im^2))];
sa = NIntegrate[density[u, 1], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
Print["Asymptotic spectral density per squared mass = ",N[sa^2/(72 Pi^2),14]];
(* For two fixed masses, separately integrate the Feynman parameter
   and the invariant-mass phase-space form. *)
direct = -NIntegrate[Log[1+3 x (1-x)/(x+4(1-x))],{x,0,1},WorkingPrecision->25];
spectral = -NIntegrate[3 Sqrt[(1-9/z)(1-1/z)]/(z(z+3)),{z,9,Infinity},
  WorkingPrecision->25];
If[Abs[direct-spectral]>10^-18,Exit[1]];
Print["Two-mass subtraction: parameter=",N[direct,14],", dispersion=",N[spectral,14]];
(* Integrate the actual positive amplitude measure over the mass
   triangle directly, without the log-mass coordinate of Rust. *)
measure[a_?NumericQ] := Module[{ell,beta,re,im},
  ell = 2 Log[a]; beta = Sqrt[Max[0,1-1/a^2]];
  re = .02-.05/a^2-beta^2(-2+beta(ell+2 Log[1+beta]))/(8 Pi^2);
  im = beta^3/(8 Pi);
  2 im/(a Pi(re^2+im^2))];
pair[z_?NumericQ] := Module[{m = Sqrt[z]},
  If[m<=2,Return[0.]];
  NIntegrate[measure[a] measure[b]
    Sqrt[Max[0,(1-(a+b)^2/z)(1-(a-b)^2/z)]],
    {a,1,m-1},{b,1,m-a},AccuracyGoal->8,PrecisionGoal->7]/(72 Pi^2)];
Do[With[{answer=pair[z]},Print["z=",z,", pair-density=",N[answer,13]];
   If[!NumberQ[answer]|| Abs[answer-ref]>2*^-7,Exit[1]]],
  {z,{16.,100.}},{ref,{If[z==16.,.475043193405,1.997783182439]}}];
