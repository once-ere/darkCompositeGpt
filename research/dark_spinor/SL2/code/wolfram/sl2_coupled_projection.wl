(* DS-B94. Independently solve the constant-gap projection using exact
   rational model parameters, adaptive angular integration, and matrix
   inversion for the two transverse fields. *)
mass=3; kf=2; speed=kf/mass; g2=4/25; dos=mass kf/(2 Pi^2);
chi0=2 g2 dos; kd=chi0 speed^2/3;
q=2/5; nu=2/25; shell=1/10; weight=1/2;
maxwell=q^2+nu^2; f=(7/10)/(1+(nu/(3/20))^2);
h[z_?NumericQ] := If[z==0,2/3,
 (1-ArcSinh[Sqrt[z]]/(Sqrt[z] Sqrt[1+z]))/z];
polarization[gap_?NumericQ] := Module[{w,a},
 If[gap==0,Return[{chi0,kd NIntegrate[
   3(1-x^2) nu^2/(2(nu^2+(speed q x)^2)),{x,0,1},
   WorkingPrecision->32,AccuracyGoal->21]}]];
 w=speed q/(2 gap); a=nu/(2 gap);
 {chi0 NIntegrate[(w x)^2 h[(w x)^2],{x,0,1},
   WorkingPrecision->32,AccuracyGoal->21],
  kd NIntegrate[3 a^2(1-x^2) h[a^2+(w x)^2]/2,{x,0,1},
   WorkingPrecision->32,AccuracyGoal->21]}];
response[gap_?NumericQ] := Module[{c,k,dl,cov,dt,wt,z},
 {c,k}=polarization[gap]; dl=1/(q^2+c);
 cov=Inverse[{{maxwell+k,k},{k,1/f+k}}];
 dt=cov[[1,1]]; wt={1,1}.cov.{1,1};
 z=(cov[[1,1]]+cov[[2,1]])/dt;
 {c,k,dl,dt,wt,z,g2 dos (dl+weight speed^2 wt)}];
gapEquation[d_?NumericQ] := Last[response[d]] ArcSinh[shell/d]-1;
sol=d/.FindRoot[gapEquation[d]==0,{d,43/10000},
 WorkingPrecision->40,AccuracyGoal->19,PrecisionGoal->19];
If[Abs[gapEquation[sol]]>10^-17,Exit[1]];
res=response[sol];
normal=shell/Sinh[1/Last[response[0]]];
fmt[row_] := StringRiffle[ToString[InputForm[N[#]]]&/@row,","];
Print["DS-B94 gap,chi,K_T,D00,D_T,W_T,vertex,frozen_gap"];
Print[fmt[Join[{sol},Most[res],{normal}]]];
Print["DS-B94 sampled_gap,residual"];
Do[Print[fmt[{p,gapEquation[p]}]],{p,{19/5000,1/200,1/100,3/200}}];
Exit[0];
