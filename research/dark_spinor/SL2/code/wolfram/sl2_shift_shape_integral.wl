(* DS-G98l. Symbolic Gram matrix, exact area, and independent
   Gaussian pairing for the shape-sphere calculation. *)
r=Array[rr,{3,3}]; eps=LeviCivitaTensor[3];
m=Table[Sum[eps[[i,j,k]] r[[i,a]],{i,3}],{j,3},{a,3},{k,3}];
m=Flatten[#,1]&/@m;
gram=Expand[m.Transpose[m]-(Total[Flatten[r]^2] IdentityMatrix[3]-r.Transpose[r])];
If[gram=!=ConstantArray[0,{3,3}],Exit[1]];
Print["Symbolic normal Gram identity verified."];
area=2 Pi^3/Gamma[3];
Print["Undamped isotropic pairing: ",N[area/(2 2^(3/2)),16]];
Do[
 (* Integrate directly in the support of the projected sphere density. *)
 value=4 Pi NIntegrate[x^2 Exp[-x^2/(2 tau)] (1-x^2/2)^2,{x,0,Sqrt[2]},
   WorkingPrecision->25,PrecisionGoal->13]/(2 Pi tau)^(3/2);
 Print["Damping and ratio: ",{tau,N[value,16]}],
 {tau,{1,1/10,1/100,1/1000,1/10000}}];
