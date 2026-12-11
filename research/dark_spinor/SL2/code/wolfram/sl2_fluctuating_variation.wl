(* DS-G97m. Cross-check the seven-link variation using K_1 and independent
   adaptive quadrature in the original rapidity coordinate. *)
linkCount=7;
scaledTotal[e_] := e BesselK[1,e];
(* J_0(R) integrates the undamped Haar radial density over a finite cap. *)
capLimit=Integrate[Sinh[r]^2,{r,0,2}];
If[FullSimplify[capLimit-Sinh[4]/4+1]=!=0,Exit[1]];
limitingCdf[y_] := Integrate[v Exp[-v],{v,0,y},Assumptions->y>0];
If[FullSimplify[limitingCdf[y]-(1-(1+y) Exp[-y]),y>0]=!=0,Exit[2]];
cutIntegral[e_,rmax_] := e^2 NIntegrate[
 Sinh[r]^2 Exp[-e Cosh[r]],{r,0,rmax},
 WorkingPrecision->36,AccuracyGoal->23,PrecisionGoal->23];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-G97m epsilon,scaled_one_link_variation,scaled_seven_link_variation,compact_fraction"];
Do[With[{total=scaledTotal[e]},
 csv[{e,total,total^linkCount,(cutIntegral[e,2]/total)^linkCount}]],
 {e,{1/10,1/100,1/1000,1/10000,1/100000,1/1000000}}];
Print["DS-G97m scaled_radial_cutoff,epsilon,max_cdf,max_cdf_limit"];
Do[With[{total=scaledTotal[e]},
 csv[{y,e,(cutIntegral[e,ArcCosh[y/e]]/total)^linkCount,limitingCdf[y]^linkCount}]],
 {y,{1/2,1,2,4,8}},{e,{1/10,1/1000,1/100000}}];
Exit[0];
