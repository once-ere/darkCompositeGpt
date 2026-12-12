(* Independent simplex integration and explicit gamma-matrix trace.
   Run from the repository root using the local WolframKernel. *)
ClearAll["Global`*"];
id = IdentityMatrix[4];
(* Hermitian gamma matrices: spatial factors use Pauli matrices and
   the Euclidean fourth direction exchanges the two spinor blocks. *)
g = Join[Table[KroneckerProduct[PauliMatrix[2], PauliMatrix[j]], {j, 3}],
  {KroneckerProduct[PauliMatrix[1], IdentityMatrix[2]]}];
g5 = Dot @@ g;
slash[v_] := Sum[v[[j]] g[[j]], {j, 4}];
aa = {a1, a2, a3, a4}; bb = {b1, b2, b3, b4}; cc = {c1, c2, c3, c4};
traceEntry[i_, j_] := Expand[Tr[(m id - I slash[aa]).(m id - I slash[bb]).
    (I g[[i]]).(m id - I slash[cc]).(I g[[j]])]];
formula[i_, j_] := 4 m ((aa.bb - aa.cc - bb.cc - m^2) KroneckerDelta[i, j] -
    aa[[i]] bb[[j]] + aa[[j]] bb[[i]] + (aa[[i]] + bb[[i]]) cc[[j]] +
    (aa[[j]] + bb[[j]]) cc[[i]]);
traceCheck = And @@ Flatten[Table[Expand[traceEntry[i, j] - formula[i, j]] === 0,
    {i, 4}, {j, 4}]];
If[!traceCheck, Exit[1]];
Print["Exact trace at all entries: ", traceCheck];

(* Check the adjoint relation on a finite two-site spinor matrix with
   independent scalar and pseudoscalar fields and a generic anti-Hermitian
   hopping term that anticommutes with gamma5. *)
c5 = KroneckerProduct[IdentityMatrix[2], g5];
h = I KroneckerProduct[{{1, 2 + I}, {2 - I, -3}}, g[[2]]];
d0 = h + KroneckerProduct[DiagonalMatrix[{2, 3}], id];
p = I KroneckerProduct[DiagonalMatrix[{5, 7}], g5];
phaseCheck = Expand[c5.ConjugateTranspose[d0 + p].c5 - (d0 - p)] === ConstantArray[0, {8, 8}];
If[!phaseCheck, Exit[1]];
Print["Exact finite-matrix pseudoscalar reversal: ", phaseCheck];

(* A transpose accompanies reversal of the order of the vector probes. *)
one[q_, k_] := Module[{a, b, c, shift},
  a = y q + (1 - x) k; b = -(1 - y) q - x k; c = y q - x k;
  shift = x y (q + k).(q + k) + x (1 - x - y) k.k + y (1 - x - y) q.q;
  ((a.b - a.c - b.c + shift) id - Outer[Times, a, b] + Outer[Times, b, a] +
    Outer[Times, a + b, c] + Outer[Times, c, a + b])/(1 + shift)];
(* Clenshaw–Curtis integrates the same domain with cosine-spaced
   nodes and weights found by exact integration of Chebyshev polynomials. *)
grid = N[(1 - Cos[Pi Range[0, 24]/24])/2];
moments = Table[If[OddQ[r], 0, 1/(1 - r^2)], {r, 0, 24}];
weights = LinearSolve[N[Table[Cos[Pi r j/24], {r, 0, 24}, {j, 0, 24}]], N[moments]];
integrate[q_, k_] := Module[{kernel = one[N[q], N[k]] + Transpose[one[N[k], N[q]]]},
  -Sum[With[{xx = grid[[a]], uu = grid[[b]]},
      weights[[a]] weights[[b]] (1 - xx) (kernel /. {x -> xx, y -> (1 - xx) uu})],
    {a, 1, Length[grid]}, {b, 1, Length[grid]}]/(4 Pi^2)];
q = {0, 0, 0, 1}; k = {2/5, -1/5, 1/2, -3/4};
t = integrate[q, k];
ward = Max[Abs[Join[q.t, t.k]]];
If[ward > 10^-12, Exit[1]];
Print["Oblique T11 = ", N[t[[1, 1]], 14]];
Print["Oblique T14 = ", N[t[[1, 4]], 14]];
Print["Largest absolute Ward residual = ", N[ward, 5]];
soft = integrate[q, -q][[1, 1]];
derivative = -NIntegrate[x (1 - x)/(1 + x (1 - x)), {x, 0, 1},
    WorkingPrecision -> 25]/Pi^2;
If[Abs[soft - derivative] > 10^-12, Exit[1]];
Print["Soft scalar T11 = ", N[soft, 14]];
Print["Mass derivative = ", N[derivative, 14]];
