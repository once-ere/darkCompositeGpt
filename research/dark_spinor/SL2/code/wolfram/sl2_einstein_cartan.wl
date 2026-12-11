(* DS-G97e: arbitrary antisymmetric contorsion, exact elimination. *)
metric={1,-1,-1,-1};
slots=Select[Tuples[Range[4],3],#[[2]]<#[[3]]&];
coords=Array[k,Length[slots]];
lookup=AssociationThread[slots->coords];
low[a_,b_,c_] := Which[b<c,lookup[{a,b,c}],b>c,-lookup[{a,c,b}],True,0];
j=Array[j5,4];
curv=Sum[metric[[a]] metric[[b]] metric[[c]]
  (low[a,a,c] low[b,c,b]-low[b,a,c] low[a,c,b]),{a,4},{b,4},{c,4}];
source=-Sum[Signature[{a,b,c,d}] low[a,b,c] metric[[d]] j[[d]]/4,{a,4},{b,4},{c,4},{d,4}];
action=Expand[-curv/(2 kap)+source];
gradient=D[action,{coords}];
hessian=D[gradient,{coords}];
det=FullSimplify[Det[hessian],kap>0];
candidate=Table[-kap Sum[Signature[Append[slot,d]] j[[d]],{d,4}]/4,{slot,slots}];
rules=Thread[coords->candidate];
stationary=Expand[gradient/.rules];
contact=Expand[action/.rules];
norm=j.DiagonalMatrix[metric].j;
If[det=!=256/kap^24 || stationary=!=ConstantArray[0,24] ||
 Expand[contact-3 kap norm/16]=!=0,Exit[1]];
Print["DS-G97e Hessian_determinant=",det," stationary_max=",
 Max[Abs[stationary]]," contact=",contact];
Exit[0];
