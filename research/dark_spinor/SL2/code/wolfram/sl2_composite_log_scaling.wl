(* Independent exact characteristic function for the finite Fourier model. *)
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
spec = spectral[160];
(* Count allowed real Fourier coordinates by pairing sums of two
   squares. Positive and negative vectors count the two real modes. *)
counts[L_] := Module[{pairs},
  pairs = Counts[Flatten[Outer[Plus, Range[-L,L]^2, Range[-L,L]^2]]];
  Table[Total[Table[Lookup[pairs,j,0] Lookup[pairs,n-j,0],{j,0,n}]],{n,0,L^2}]];
amp[s_] := Total[Rest[spec[[All,2]]]/(s+Rest[spec[[All,1]]])]/3;
benchmark[L_] := Module[{g, w, variance, u, phi, joint, third},
  g = counts[L]; w = Table[amp[n]/(2 Pi)^2,{n,0,L^2}];
  variance = 2 g.(w^2); u = w/Sqrt[variance];
  (* The Gaussian integral is elementary at each mode. Use the
     complex logarithm before summing, with the continuous branch
     fixed by the right-half-plane argument 1-2 i u. *)
  phi = g.(-I u - Log[1-2 I u]/2);
  third = 8 g.(u^3);
  joint = amp[0] (1-1/(1-2 I First[u]))/2;
  Print["L=", L, ", variance=", N[variance,13], ", third=", N[third,13],
    ", log phi=", N[phi,13], ", joint difference=", N[joint,13]];
  {variance, third, phi}];
checks = benchmark /@ {4,8,16};
If[Abs[checks[[3,1]]-8.324987666759] > 10^-9 ||
   Abs[checks[[3,3]] - (-.499960432461-.002651767637 I)] > 10^-9, Exit[1]];
