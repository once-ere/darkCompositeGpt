(* Independent radial moment checks and the algebraic Lorentz rank. *)
mean[e_,f_] := NIntegrate[Exp[-y] Sqrt[y^2-e^2] f[y],{y,e,1+e,Infinity},
 WorkingPrecision->27,AccuracyGoal->18]/
 NIntegrate[Exp[-y] Sqrt[y^2-e^2],{y,e,1+e,Infinity},
 WorkingPrecision->27,AccuracyGoal->18];
Do[Print["eps=",e,": norm²=",N[mean[e,2#&],14],
  ", small²/eps²=",N[mean[e,1/(#+Sqrt[#^2-e^2])&],14]],{e,{1,1/10,1/100,1/1000}}];
k={{1,1},{-1,1}}/Sqrt[2];
j=DiagonalMatrix[{I,-I}];
w=k.DiagonalMatrix[{Sqrt[2],0}].j;
winv=ConjugateTranspose[j].DiagonalMatrix[{0,Sqrt[2]}].ConjugateTranspose[k];
pauli=Prepend[PauliMatrix /@ Range[3],IdentityMatrix[2]];
lorentz=Table[Tr[pauli[[a]].w.pauli[[b]].ConjugateTranspose[w]]/2,{a,4},{b,4}];
rank=MatrixRank[lorentz];
If[rank!=1 || w.winv=!=ConstantArray[0,{2,2}],Exit[1]];
Print["Rank of the scaled Lorentz action in the limiting example = ",rank];
