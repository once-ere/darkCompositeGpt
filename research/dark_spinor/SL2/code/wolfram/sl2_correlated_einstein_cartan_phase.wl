(* Independent Hermitian-matrix representation and scalar contraction check. *)
basis = Table[PauliMatrix[i], {i, 0, 3}];
lorentz[f_] := Table[Tr[basis[[a]].(f.basis[[j]]+basis[[j]].ConjugateTranspose[f])]/2,
 {a, 1, 4}, {j, 1, 4}];
eta = {1,-1,-1,-1};
(* The two connected components of the boost example have only F12 nonzero. *)
x = (4/5) PauliMatrix[1];
y = (11/10) PauliMatrix[2];
f = x.y-y.x;
rr = 2 eta[[3]] lorentz[f][[2,3]];
en = Tr[ConjugateTranspose[f].f];
If[{rr,en} =!= {-176/25,3872/625}, Exit[1]];
Print["Unit coframe: R=", rr, ", I=", en];
pairs = Subsets[Range[4],{2}];
generators = Join[Rest[basis], I Rest[basis]];
rowNorms = Function[p, Total[(lorentz[#][[p[[1]],p[[2]]]] & /@ generators)^2]/2] /@ pairs;
If[rowNorms =!= ConstantArray[2,6], Exit[1]];
Print["Contraction bound: ", 2 Sqrt[Total[rowNorms]]];
phase = rr/100-1/50;
Print["Illustrative phase: ", N[phase,14], ", exp(i phase)=",N[Exp[I phase],16]];
