(* Independent check of the heat-time pair counterterms. *)
(* Diagonalize the orthonormal Legendre recurrence matrix. The first
   components of its normalized eigenvectors give Gauss weights. *)
rule[n_, a_, b_] := Module[{off, matrix, eig, vec},
  off = N[Table[j/Sqrt[4 j^2 - 1], {j, n - 1}]];
  matrix = DiagonalMatrix[off, 1] + DiagonalMatrix[off, -1];
  {eig, vec} = Eigensystem[matrix];
  Transpose[{(a + b + (b - a) eig)/2, (b - a) vec[[All, 1]]^2}]];
(* Positive measures in the reference logarithmic mass coordinate.
   Each entry gives squared spectral mass followed by amplitude,
   phase and transverse-vector weights in this order. *)
spectral[n_] := Prepend[Cases[rule[n, 0., 1.], {u_, w_} :>
  Module[{ell, beta, ln, v, re0, a, p, t, im, jac},
    ell = (u/(1-u))^2;
    If[ell > 700., Nothing,
      beta = Sqrt[1 - Exp[-ell]]; ln = ell + 2 Log[1 + beta]; v = beta - beta^3/3;
      re0 = (-2 + beta ln)/(8 Pi^2);
      a = .02 - .05 Exp[-ell] - beta^2 re0; p = .02 - re0;
      t = .01 - (-16/9 + 2 beta^2/3 + v ln)/(8 Pi^2);
      im = {beta^3, beta, v}/(8 Pi); jac = 2 u/(1-u)^3;
      Prepend[w jac im/(Pi ({a, p, t}^2 + im^2)), Exp[ell]]]]],
  {0., 0., 50., 100.}];
density[u_?NumericQ, channel_] := Module[{ell, e, beta, re0, re, im},
  ell = (u/(1-u))^2; e = If[ell > 120, 0, Exp[-ell]];
  beta = Sqrt[1-e]; re0 = (-2 + beta (ell+2 Log[1+beta]))/(8 Pi^2);
  re = If[channel == 1, 1/50-e/20-beta^2 re0, 1/50-re0];
  im = If[channel == 1, beta^3, beta]/(8 Pi);
  2 u im/((1-u)^3 Pi (re^2+im^2))];
sa = NIntegrate[density[u, 1], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
sp = 50 + NIntegrate[density[u, 2], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
(* The independent log-spectral integrals above include all spectral
   mass. At a finite heat time the direct propagators can omit masses
   beyond machine exponent range, as their weights are suppressed. *)
spec=spectral[176]; {mu,amp,phase,vec}=Transpose[spec];
slope[{a_,b_}] := {12a+4b,12b+4a};
limit = slope[{sa,sp}]/(48 Pi^2);
Print["Limiting tau times slopes: ",N[limit,14]];
(* Compactify the spatial radius independently of the Rust map.
   Let r=x/(sqrt(t)(1-x)); the exponent becomes time independent. *)
test[t_] := Module[{j, integrand, v, beta, s = 4},
  integrand[x_?NumericQ,weights_] := Module[{r=x/(Sqrt[t](1-x))},
    If[x>.96,0.,t r^2 Exp[-2t r^2] Total[weights/Sqrt[r^2+mu]]/
      (Sqrt[t](1-x)^2 12 Pi^2)]];
  v = Table[NIntegrate[integrand[x,j],{x,0,.2,.5,.8,1},
       Method->{"GlobalAdaptive","SymbolicProcessing"->0},AccuracyGoal->11],{j,{amp,phase}}];
  beta = slope[v];
  Print["tau=",t,": beta=",InputForm[beta],", constant=",InputForm[beta (Exp[-2t s]-1)/t],
    ", both=",InputForm[beta (Exp[-2t s]-1+2t s)/t]];
];
Scan[test,{.25,.01,.0001,.000001}];
(* Continuum Taylor matching is algebraic, independent of the quadrature. *)
Clear[t,s,a];
If[FullSimplify[Limit[a (Exp[-2t s]-1)/t,t->0]] =!= -2 a s,Exit[1]];
If[FullSimplify[Limit[a (Exp[-2t s]-1+2t s)/t,t->0]] =!= 0,Exit[1]];
