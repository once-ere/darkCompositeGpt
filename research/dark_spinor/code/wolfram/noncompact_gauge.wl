(* Exact witnesses in the diagonal Hermitian form of SU(2,2).
   X generates an adjoint action with real nonzero eigenvalues. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
comm[a_,b_] := a.b-b.a;
unit[a_,b_] := Normal[SparseArray[{{a,b}->1},{4,4}]];
h = DiagonalMatrix[{1,1,-1,-1}];
x = unit[1,3]+unit[3,1];
y = I(unit[1,1]-unit[3,3]);
z = I(unit[1,3]-unit[3,1]);
zero = ConstantArray[0,{4,4}];
belongs[a_] := Tr[a] === 0 && ConjugateTranspose[a].h+h.a === zero;
v1 = y-z; v2 = y+z;
(* Check the basis change from the off-diagonal Hermitian form as well. *)
id = IdentityMatrix[2]; n = 0 id;
transform = ArrayFlatten[{{id,id},{id,-id}}]/Sqrt[2];
j = ArrayFlatten[{{n,id},{id,n}}];
check["DS-G15", And @@ (belongs /@ {x,y,z}) && v1 =!= zero && v2 =!= zero &&
  comm[x,v1] === 2 v1 && comm[x,v2] === -2 v2 &&
  ConjugateTranspose[transform].j.transform === h,
  "real nonzero adjoint eigenvalues force null directions of invariant forms"];
norm[a_] := -Re[Tr[a.a]];
energy[a_] := (1^2+2^2) norm[a]/2;
check["DS-G16", {norm[x],norm[y],energy[x],energy[y]} === {-2,2,-5,5},
  "fundamental trace form and quadratic energies have both signs"];
