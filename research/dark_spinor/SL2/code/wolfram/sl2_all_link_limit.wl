(* DS-G97s. Integrate the coframe polynomials exactly and compute independent
   Haar radial moments using modified Bessel functions. *)
variables = Array[u, 13];
e = IdentityMatrix[4] + Prepend[Prepend[#, 0] & /@ Partition[Drop[variables, 4], 3], Take[variables, 4]];
pairs = Subsets[Range[4], {2}];
(* Rows of E carry frame indices. Columns of E carry coordinate indices. *)
minor[p_, r_] := (-1)^(Total[p] + Total[r]) Det[e[[Complement[Range[4], r], Complement[Range[4], p]]]];
boost[p_] := minor[p, #] & /@ Take[pairs, 3];
rotation[p_] := minor[p, #] & /@ Drop[pairs, 3];
square[v_] := v.v;
edge[i_] := Total[(If[i == First[#], 1, If[i == Last[#], -1, 0]] boost[#]) & /@ pairs];
polys = {Total[square[boost[#]] & /@ pairs], Total[square[rotation[#]] & /@ pairs], Total[square[edge[#]] & /@ Range[4]]};
moment[n_] := If[EvenQ[n], (1/10)^n/(n + 1), 0];
average[p_] := Total[(Last[#] Times @@ (moment /@ First[#])) & /@ CoefficientRules[Expand[p], variables]];
means = average /@ polys;
If[(polys /. Thread[variables -> 0]) =!= {3, 3, 6}, Exit[1]];
If[means =!= {15201/5000, 30603/10000, 15201/2500}, Exit[2]];
(* Integrate the relative angle first. Its uniform cosine is the only
   angular variable in the bi-rotation-invariant radial product law. *)
angular = FullSimplify[Integrate[(4 (c d + f g x)^2 - 1)/6, {x, -1, 1}] /. {f^2 -> c^2 - 1, g^2 -> d^2 - 1}];
If[Expand[angular - (4 c^2 - 1) (4 d^2 - 1)/9] =!= 0, Exit[3]];
Print["Coframe averages {A,B,D}: ", means];
variance[eps_, m_, q_] := With[{p = 3/4 ((eps^2 + 4 q/3)^4 - eps^8), l = m^6 q/3},
  ({2 p/3 - 2 l, 2 eps^8/3 + 2 p/9, l}.means)];
(* K_n(eps) = integral of exp(-eps cosh(r)) cosh(n r) from zero to infinity. *)
Do[
  k[n_] := BesselK[n, eps];
  m = eps (k[3] - k[1])/(2 (k[2] - k[0]));
  q = eps^2 (k[4] - 4 k[2] + 3 k[0])/(4 (k[2] - k[0]));
  Print[N[{eps, m, q, variance[eps, m, q]/4096}, 15]],
  {eps, 2^-Range[2, 6]}];
limit = variance[0, 2, 6]/4096;
Print["Exact limiting phase variance: ", limit];
Print["Limiting normalized oscillatory integral: ", N[Exp[-limit/2], 15]];
(* Use a symbolic Lorentz matrix L. Only its metric transpose is needed
   to calculate projections that have the reversed link orientation. *)
lorentz = Array[l, {4, 4}];
metric = DiagonalMatrix[{1, -1, -1, -1}];
time = DiagonalMatrix[{1, 0, 0, 0}];
boostVector[z_] := Table[z[[1, i]] + z[[i, 1]], {i, 2, 4}];
rotationVector[z_] := (z[[#[[1]], #[[2]]]] - z[[#[[2]], #[[1]]]]) & /@ Subsets[Range[2, 4], {2}];
projected = {lorentz.time, time.lorentz.time, time.metric.Transpose[lorentz].metric};
If[boostVector /@ projected =!= {lorentz[[2 ;; 4, 1]], {0, 0, 0}, -lorentz[[2 ;; 4, 1]]}, Exit[4]];
If[rotationVector /@ projected =!= ConstantArray[0, {3, 3}], Exit[5]];
Print["Conditional boost and rotation projections verified symbolically"];
