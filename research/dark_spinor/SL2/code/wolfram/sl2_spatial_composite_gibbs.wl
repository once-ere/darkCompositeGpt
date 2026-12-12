(* Independent Fourier test of the spatial-only filtered composite. *)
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
spec = spectral[144]; {masses,amps,phases,vectors}=Transpose[spec];
(* Cache the covariance evaluated at integer squared momentum. *)
cv[s_Integer] := cv[s] = {Total[amps/(s+masses)],Total[phases/(s+masses)]}/3;
h[x_] := Exp[-x/4];
filter[p_,r_] := h[p]+h[r]-h[p] h[r];
If[!TrueQ[Simplify[filter[p,0]==1&&filter[0,p]==1]],Exit[1]];
(* Enumerate actual vectors in the spatial box and group the pairs
   of squared norms. The outgoing spatial vector is (1,0,0). *)
positions=Tuples[Range[-10,10],3];
q={1,0,0};
good=Select[positions, #!={0,0,0}&&q-#!={0,0,0}&&Max[Abs[q-#]]<=10&];
pairs=Counts[({#.#,(q-#).(q-#)}& /@ good)];
test[time_] := Total[KeyValueMap[Function[{pair,count},
  With[{a=pair[[1]],b=pair[[2]]},
    (2 count filter[a,b]^2/(2 Pi)^4) Total[Table[
      cv[k^2+a] cv[(time-k)^2+b],{k,Max[-16,time-16],Min[16,time+16]}]]]],
  pairs]];
checks=test /@ {0,1,4};
Print["Both temporal inputs cut at 16, temporal transfer=(0,1,4): ", InputForm[checks]];
If[Max[Abs[Flatten[checks-{{.557569001260,5.893184373523},{.537044843747,5.318049745427},
  {.358502869331,2.453269244128}}]]]>10^-10,Exit[1]];
