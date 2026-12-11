(* DS-G97a: confirm the determinant-only soft channels and exact integral. *)
diag=DiagonalMatrix[{1,1,z}];
adj=DiagonalMatrix[{z,z,1}];
If[Expand[diag.adj-Det[diag] IdentityMatrix[3]]=!=ConstantArray[0,{3,3}],Exit[1]];
answer=Integrate[Exp[-d^2/(4eps)]/(d^2+4eps^2),{d,-Infinity,Infinity},
 Assumptions->eps>0];
scaled=FullSimplify[eps answer/(2 Sqrt[Pi]),eps>0];
expected=Sqrt[Pi] Exp[eps] Erfc[Sqrt[eps]]/4;
If[FullSimplify[scaled-expected,eps>0]=!=0,Exit[2]];
limit=Limit[scaled,eps->0,Direction->"FromAbove"];
Print["DS-G97a exact_scaled_integral=",scaled," limit=",limit,
 " sample_1e_minus_8=",N[scaled/.eps->1/10^8,14]];
If[limit=!=Sqrt[Pi]/4,Exit[3]];
Exit[0];
