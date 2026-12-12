(* Compute the covariance through separate Fourier sums and differentiate
   termwise for the derivative variance. The constant mode cancels. *)
c[t_] := 8 NSum[Cos[2 Pi n t]/(1+(2 Pi n)^2)^8,{n,1,Infinity},
 WorkingPrecision->35,AccuracyGoal->25];
d = 8 NSum[(2 Pi n)^2/(1+(2 Pi n)^2)^8,{n,1,Infinity},
 WorkingPrecision->35,AccuracyGoal->25];
Do[
 r = (c[4 h]-2 c[3 h]+c[2 h])/h^2;
 If[!(r<0),Exit[1]];
 Print["h=",h,": reflected=",N[r,15],", variance=",N[d,15],", ratio=",N[r/d,14]];
 ,{h,{1/20,1/40,1/100,1/200}}];
