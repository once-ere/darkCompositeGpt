(* Independent check of heat-smoothed variances on the refining 4D torus. *)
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
(* An integer tuple carried as sorted absolute coordinates has the
   following permutation and sign multiplicity. No heat mode is omitted
   from the lattice branches. *)
rep[limit_] := Flatten[Table[{a,b,c,d},{a,0,limit},{b,a,limit},{c,b,limit},{d,c,limit}],3];
multiplicity[v_] := 24 2^Count[v, Except[0]]/(Times @@ (Factorial /@ Values[Counts[v]]));
spec = spectral[128]; {masses,amps,phases,vectors} = Transpose[spec];
variance[n_] := Module[{limit, k2, dir, vals, sum},
  limit = If[n == Infinity, 14, (n-1)/2];
  dir = If[n == Infinity, N[Range[0,limit]^2],
    N[4 Sin[Pi Range[0,limit]/n]^2/(2 Pi/n)^2]];
  vals = Rest[rep[limit]];
  sum = Total[Map[Function[v,
    With[{s = Total[dir[[v+1]]]},
      multiplicity[v] Exp[-s/2] {Total[amps/(s+masses)],Total[phases/(s+masses)]}]],
    vals]];
  sum/(3 (2 Pi)^4)];
sample[n_] := Module[{out, a, p, e},
  out = variance[n]; {a,p} = out;
  (* Independent Gaussian fourth moments determine the expected action. *)
  e = (2 Pi)^4 (3 a^2+2 a p+3 p^2);
  Print["n=", n, ": v_sigma=",N[a,13]," v_pi=",N[p,13]," E[S4]=",N[e,13],
    " Jensen lower bound=",N[Exp[-e/5],13]];
  out];
data = sample /@ {9,17,33,Infinity};
If[Max[Abs[Last[data]-{.044566558057,.178878086021}]] > 10^-9, Exit[1]];
