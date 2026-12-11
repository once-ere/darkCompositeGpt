(* DS-G89: independent exact mixed-bracket and grading check. *)
pauli = {IdentityMatrix[2], {{0,1},{1,0}}, {{0,-I},{I,0}}, {{1,0},{0,-1}}};
bar = Join[{First[pauli]}, -Rest[pauli]];
zero = ConstantArray[0,{2,2}];
p[k_,a_] := I/2 ArrayFlatten[{{zero,pauli[[a]]},{k bar[[a]],zero}}];
q = DiagonalMatrix[{1,1,-1,-1}];
br[a_,b_] := a.b-b.a;
lorentz[m_] := Module[{x=m[[1;;2,1;;2]],y=m[[3;;4,3;;4]]},
  ArrayFlatten[{{x-Tr[x]/2 IdentityMatrix[2],zero},{zero,y-Tr[y]/2 IdentityMatrix[2]}}]];
actual = Table[br[p[k,a],p[-k,b]],{k,{-1,1}},{a,4},{b,4}];
eta=DiagonalMatrix[{1,-1,-1,-1}];
If[actual =!= Table[k eta[[a,b]] q/2,{k,{-1,1}},{a,4},{b,4}],Exit[1]];
If[!AllTrue[Flatten[Table[lorentz[br[q,p[k,a]]],{k,{-1,1}},{a,4}],1], #==ConstantArray[0,{4,4}]&],Exit[1]];
Print["DS-G89 mixed_vector_bracket_is_grading=True grading_vector_bracket_has_no_Lorentz_projection=True"];
(* DS-G90 and DS-G91: differentiate the wedge polynomial in a coframe. *)
f=Array[x,{4,4}];
vars=Flatten[f];
epsilon=Normal[LeviCivitaTensor[4]];
wedge=Sum[epsilon[[a,b,c,d]] epsilon[[a,b,i,j]] f[[c,i]] f[[d,j]],{a,4},{b,4},{c,4},{d,4},{i,4},{j,4}];
hess=Table[D[wedge,u,v],{u,vars},{v,vars}];
grading=2 eta;
If[Sort[Eigenvalues[hess]] =!= Join[ConstantArray[-4,9],ConstantArray[4,6],{12}],Exit[1]];
If[MatrixRank[hess]!=16 || MatrixRank[grading]!=4,Exit[1]];
Print["DS-G90 opposite_wedge_rank=",MatrixRank[hess]," grading_rank=",MatrixRank[grading]];
If[MatrixRank[(1+2 chi)hess /. chi -> -1/2]!=0 || MatrixRank[hess/. chi -> 0]!=16, Exit[1]];
Print["DS-G91 first_rank_loss_chi=",chi/.First[Solve[1+2 chi==0,chi]]];
