(* Independent image-covariance calculation of the variance of the
   half-circle increment, and direct Fourier coefficient integration
   for the cosine test. *)
cov[w_,t_] := (Exp[-w t]+Exp[-w (1-t)])/(2 w (1-Exp[-w]));
coef[n_] := Integrate[Cos[2 Pi t] Exp[-2 Pi I n t],{t,0,1}];
If[Table[coef[n],{n,-2,2}] =!= {0,1/2,0,1/2,0},Exit[1]];
Do[
 a=2(cov[w,0]-cov[w,1/2]);
 v=Total[Table[Abs[coef[n]]^2 (2 Pi n)^2/((2 Pi n)^2+w^2),{n,-2,2}]];
 char=Exp[-(3/10)^2 v/2];
 If[!TrueQ[FullSimplify[a==Tanh[w/4]/w]],Exit[1]];
 Print["omega=",w,": ",N[{a,v,char},16]];
 ,{w,{1,4}}];
