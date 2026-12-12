(* Independent multiplicity sum for four Fourier directions. *)
cut = 8;
p[x_] := 1 + 2 Sum[x^(j^2), {j, 1, cut}];
counts = CoefficientList[Expand[p[x]^4], x];
a = 4 Pi^2;
(* The mean of k_1^2 on a radial orbit is one fourth of |k|^2. *)
v = Sum[counts[[n + 1]]/(1 + a n)^8, {n, 1, Length[counts] - 1}];
d = Sum[counts[[n + 1]] (a n/4)/(1 + a n)^8, {n, 1, Length[counts] - 1}];
vt = (80/12) a^-8 cut^-12;
dt = 8 a^-7 cut^-10;
Print["Nonzero variance, derivative variance: ", N[{v, d}, 16]];
Print["Analytic tail bounds: ", N[{vt, dt}, 10]];
(* Verify the curvature commutator Wick coefficient in an independent
   matrix basis. Each real Gaussian coefficient has variance one here. *)
g = Flatten[Table[{PauliMatrix[j], I PauliMatrix[j]}, {j, 3}], 1];
comm[x_, y_] := x.y - y.x;
weight[m_] := Tr[ConjugateTranspose[m].m];
cf = Total[Flatten[Table[weight[comm[x, y]], {x, g}, {y, g}]]];
If[cf =!= 192, Exit[1]];
nu = 1 + v + vt;
vol = Exp[2 nu];
plane = 24 (d + dt) + cf nu^2;
iv = plane (3/8) vol (36 + 13 Exp[4 nu] + 84 nu + 60 nu^2);
r = 4 Sqrt[3 vol iv];
Print["Moment bounds: ", N[{vol, plane, iv, r}, 16]];
If[!TrueQ[N[vol, 16] < 7.390 && N[r, 16] < 15000], Exit[1]];
