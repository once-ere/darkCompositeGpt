(* Independent derivatives and leading cutoff coefficient for the gap force. *)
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
nodes = spectral[192];
amps = nodes[[All, 2]]; phases = nodes[[All, 3]];
(* Use adaptive integration for the soft fermion mass derivatives.
   This is a direct evaluation of the common Pauli–Villars denominator. *)
cov[s_, j_] := Total[nodes[[All,j + 1]]/(s + nodes[[All, 1]])];
m = 1/2; ss = (27/20)^2; delta = 1/cov[ss, 1] - 1/cov[ss, 2];
delta0 = 1/Total[Rest[amps]/Rest[nodes[[All, 1]]]];
pv[s_, lambda_] := NIntegrate[
  Total[{1, -2, 1}/(m^2 + x (1-x) s + Range[0, 2] lambda^2)],
  {x, 0, 1}, WorkingPrecision -> 25];
(* Symbolic test of differentiating the invariant radial matching term.
   t'[m]=-2 m j0 is the derivative of the regulated fermion tadpole,
   before multiplying by its second-variation trace factor four. *)
Clear[r, mm, s, k, j, j0, a, b, t, x];
r0 = a - 8 mm^2 j0; rk = b - 8 mm^2 j[mm];
base = 4 (t[mm] - t[r]) + (r^2 - mm^2) r0/(2 mm^2);
hs = base + 2 (s + 4 r^2) j[r] + r^2 rk/mm^2;
hp = base + 2 s j[r];
actual = Simplify[(D[{hs,hp},r] /. r -> mm) /. t'[mm] -> -2 mm j0];
expected = {(2 b+a)/mm + 2 (s+4 mm^2) j'[mm], a/mm + 2 s j'[mm]};
If[Simplify[actual - expected] =!= {0,0}, Exit[1]];
Print["Exact cancellation of matching logarithms: True"];
Do[With[{common = -m pv[ss, lam]/(4 Pi^2)},
  Print["Lambda=", lam, ": matched derivatives (amplitude, phase) = ",
    N[(2 delta+delta0)/m + (ss+4 m^2) common, 13], ", ",
    N[delta0/m + ss common, 13]]], {lam, {4, 32}}];
(* Integrate total weights separately. Very large spectral masses
   contribute to the total measure even when their propagators are too
   small for machine arithmetic at the benchmark transfers. *)
density[u_?NumericQ, channel_] := Module[{ell, e, beta, re0, re, im},
  ell = (u/(1-u))^2; e = If[ell > 120, 0, Exp[-ell]];
  beta = Sqrt[1-e]; re0 = (-2 + beta (ell+2 Log[1+beta]))/(8 Pi^2);
  re = If[channel == 1, 1/50-e/20-beta^2 re0, 1/50-re0];
  im = If[channel == 1, beta^3, beta]/(8 Pi);
  2 u im/((1-u)^3 Pi (re^2+im^2))];
sa = NIntegrate[density[u, 1], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
sp = 50 + NIntegrate[density[u, 2], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
answer = (1-sa/sp)/(32 Pi^2 m);
Print["Spectral masses: amplitude=", N[sa, 14], " phase=", N[sp, 14]];
Print["Analytic L^4 coefficient of the total gap force = ", N[answer, 13]];
If[Abs[answer - .002092915555] > 10^-10, Exit[1]];
