(* Independent finite sharp-cutoff transfer and Gaussian test checks. *)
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
spec = spectral[144]; masses = Rest[spec[[All,1]]]; amps = Rest[spec[[All,2]]];
d[s_] := Total[amps/(s + masses)];
angular = rule[64, 0., 1.];
(* Independent linear radial coordinate. The Gaussian quadrature
   diagonalizes the Legendre recurrence to obtain its weights. *)
v[q_,L_] := Module[{boundary, lower, upper, pairs, kernel},
  If[q>=2 L, Return[0.]];
  lower = Max[0., q-L]; boundary = Max[lower,L-q]; upper = L;
  pairs = Join[If[boundary>lower,rule[96,lower,boundary],{}],
    If[upper>boundary,rule[80,boundary,upper],{}]];
  kernel[{k_,wk_}] := Module[{angle,d0},
    angle = If[k<=L-q,N[Pi],ArcCos[Clip[(k^2+q^2-L^2)/(2 k q),{-1.,1.}]]];
    d0 = d[k^2];
    wk k^3 d0 angle Total[Map[Function[a, With[{phi=angle a[[1]]},
      a[[2]] Sin[phi]^2 d[(q-k Cos[phi])^2+(k Sin[phi])^2]]], angular]]/(18 Pi^3)];
  Total[kernel /@ pairs]];
checks = Table[v[q,8.], {q,{0.,1.,4.}}];
Print["L=8: densities at Q=(0,1,4): ",InputForm[checks]];
If[Max[Abs[checks-{4.347922183744,4.131692153757,2.811928991080}]] > 2*^-6, Exit[1]];
If[v[16.,8.] =!= 0., Exit[1]];
(* Independent analytic Fourier norm of the Gaussian test. *)
norm = Integrate[2 q^3 Exp[-q^2],{q,0,Infinity}];
variance = Total[(#[[2]] 2 #[[1]]^3 Exp[-#[[1]]^2] v[#[[1]],8.]&) /@
  Join[rule[20,0.,2.],rule[20,2.,4.],rule[14,4.,8.],rule[12,8.,16.]]];
Print["Gaussian test normalization = ", norm, ", variance = ", InputForm[variance]];
If[!NumberQ[variance] || Abs[variance-4.010422133022] > 2*^-5, Exit[1]];

v1 = Expectation[(z^2-1)^2,z \[Distributed] NormalDistribution[]];
v4 = Expectation[(z^2-1)^4,z \[Distributed] NormalDistribution[]];
If[v4/v1^2 =!= 15, Exit[1]];
Print["Exact fourth-moment ratio = ",v4/v1^2];
