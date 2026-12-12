(* Independent Fourier inversion of the log of the exponential product. *)
survival[z_] := 1/2 + NIntegrate[
 Im[Exp[-I t Log[z/16]] Gamma[1+I t]^4]/t,
 {t,0,1,4,12,Infinity},WorkingPrecision->27,AccuracyGoal->17]/Pi;
Do[Print["z=",z,": survival=",N[survival[z],14]],{z,{1,16,100}}];
moment[p_] := 16^p Gamma[1+p]^4;
If[{moment[1],moment[2]}=!={16,4096},Exit[1]];
Print["Limiting moments ",{moment[1],moment[2]}];
(* Direct scaled radial Haar integration for the finite-damping trace. *)
mean[e_] := NIntegrate[y Exp[-y] Sqrt[y^2-e^2],{y,e,1+e,Infinity},
   WorkingPrecision->27,AccuracyGoal->18]/
 NIntegrate[Exp[-y] Sqrt[y^2-e^2],{y,e,1+e,Infinity},
   WorkingPrecision->27,AccuracyGoal->18];
Do[Print["eps=",e,": independent Haar scaled squared-trace mean=",N[mean[e]^4,14]],
 {e,{1/10,1/100,1/1000}}];
