(* Derive the reflected determinant from the image covariance and
   verify the Fourier coefficients by high-precision integration. *)
c[w_,t_] := (Exp[-w t]+Exp[-w (1-t)])/(2 w (1-Exp[-w]));
Do[
 coef=NIntegrate[c[w,x] Cos[2 Pi n x],{x,0,1},WorkingPrecision->28,AccuracyGoal->19];
 If[!TrueQ[Abs[coef-1/(w^2+4 Pi^2 n^2)]<10^-17],Exit[1]];
 ,{w,{1,4}},{n,0,3}];
t=1/10;
s=1/4;
Do[
 det=Det[Table[c[w,a+b],{a,{t,s}},{b,{t,s}}]];
 If[!TrueQ[det>0],Exit[1]];
 slope=FullSimplify[Limit[2(c[w,0]-c[w,h])/h,h->0,Direction->"FromAbove"]];
 If[slope=!=1,Exit[1]];
 Print["omega=",w,": reflected determinant=",N[det,16],
  ", scaled increment variance=",N[2000(c[w,0]-c[w,1/1000]),15]];
 ,{w,{1,4}}];
