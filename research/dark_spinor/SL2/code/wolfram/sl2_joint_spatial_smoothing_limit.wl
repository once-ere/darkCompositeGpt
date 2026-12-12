(* Independently verify the four-dimensional lattice variance. *)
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
spec=spectral[144]; masses=Rest[spec[[All,1]]]; amps=Rest[spec[[All,2]]];
cov[s_] := Total[amps/(s+masses)];
filter[t_, s_] := 2 Exp[-t s]-Exp[-2 t s];
(* Count exact integer triples with the same absolute-coordinate
   multiset. Unlike Rust's inner time loop, perform it as a vector
   sum over both signs of the full time Brillouin zone. *)
run[n_] := Module[{h=2 Pi/n,m=(n-1)/2,energy,all,tuples,times,out},
  energy=N[(2 Sin[h Range[0,m]/2]/h)^2];
  times=energy[[1+Abs[Range[-m,m]]]];
  tuples=Rest[Flatten[Table[{a,b,c},{a,0,m},{b,a,m},{c,b,m}],2]];
  out=Total[Function[v,With[{s=Total[energy[[1+v]]],
      mult=6 2^Count[v,Except[0]]/(Times@@(Factorial/@Values[Counts[v]]))},
    (2 mult/(9 (2 Pi)^4)) Total[(cov /@ (s+times))^2]
      (filter[#,s]^2& /@ {N[h],N[h^4],0.})]] /@ tuples];
  Print["n=", n, ": variances at tau=(h,h^4,0) = ",InputForm[out]];
  out];
checks=run /@ {9,17,33};
If[Max[Abs[Last[checks]-{.858449780013,15.028820219427,15.632383960763}]]>10^-8,Exit[1]];
