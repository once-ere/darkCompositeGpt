(* Independent replay of the one-leg heat product and its variance. *)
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
(* Algebraic check for retaining all constant-input terms. Expand the
   two real pair components without assigning a particular direction. *)
w[x_,y_] := x+y-x y;
If[!TrueQ[Simplify[w[x,1] == 1 && w[1,y] == 1]], Exit[1]];
phi0 = {m,0}; phi = phi0+e {a,p}; hp = phi0+e {b,r};
coefficient = Coefficient[Expand[2 phi.hp-hp.hp-m^2],e,1];
If[coefficient =!= 2 a m, Exit[1]];
Print["Constant-input coefficient and all-transfer linearization: exact."];
(* Use a rational compactification of the radial momentum, independent
   of the hyperbolic coordinate used in Rust. The finite quadrature
   samples the whole half-line. *)
nodes = spectral[192]; masses = nodes[[All,1]]; weights = nodes[[All,2]];
amp[s_] := Total[weights/(s+masses)];
heat[x_] := If[x > 300., 0., Exp[-x]];
variance[t_, q_, n_] := Module[{ang, radius},
  ang = rule[n, 0., N[Pi]]; radius = rule[2 n, 0., 1.];
  Sum[With[{u = radius[[i,1]], wu = radius[[i,2]]},
    With[{k = u/(Sqrt[t](1-u)), jac = 1/(Sqrt[t](1-u)^2)},
      Sum[With[{theta = ang[[j,1]], v = ang[[j,2]]},
        With[{r = (q-k Cos[theta])^2+(k Sin[theta])^2},
          wu v jac k^3 Sin[theta]^2 amp[k^2] amp[r]
           w[heat[t k^2],heat[t r]]^2/(18 Pi^3)]], {j,Length[ang]}]]],
    {i,Length[radius]}]];
Scan[Function[pair, With[{q = pair[[1]], ref = pair[[2]], value = variance[.25,pair[[1]],48]},
  Print["t=.25 q=",q,": V=",N[value,14]];
  If[!NumberQ[value] || Abs[value-ref] > 10^-8, Exit[1]]]],
  {{0.,.396424632367},{1.,.362478772465},{4.,.128973211772}}];
