(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_volume_clock.wl
   Compare stdout with results/cartan_volume_clock_wolfram.txt. *)
(* Independent Bianchi I kinetic reduction and momentum phase check. *)
ClearAll["Global`*"];
(* The three rates are the directions of homogeneous expansion,
   parametrized by a common logarithmic scale and two traceless
   anisotropies. *)
rates={a+bp+Sqrt[3] bm,a+bp-Sqrt[3] bm,a-2bp}/lapse;
adm=Expand[Total[rates^2]-Total[rates]^2];
Print["DS-G99p curvature_kinetic=",adm];
If[FullSimplify[adm-6(-a^2+bp^2+bm^2)/lapse^2]=!=0,Exit[1]];
phase[r_?NumericQ,u_?NumericQ,v_?NumericQ]:=
    NIntegrate[Sqrt[r^2+Exp[6x]],{x,u,v},WorkingPrecision->23,AccuracyGoal->14,PrecisionGoal->14];
(* Check phase composition by splitting the clock interval. The expanding
   branch has a fixed sign for the scale momentum in the delta-function
   weight. *)
composition=phase[1,-3/10,1/10]+phase[1,1/10,2/5]-phase[1,-3/10,2/5];
fp=FullSimplify[(-2 pAlpha)/Abs[-2 pAlpha],pAlpha<0];
tail=Integrate[2 p Exp[-p^2],{p,cut,Infinity},Assumptions->cut>0];
Print["DS-G99p expanding_delta_weight=",fp," Gaussian_tail=",tail," phase_composition=",composition];
If[fp=!=1 || FullSimplify[tail-Exp[-cut^2],cut>0]=!=0 || Abs[composition]>10^-12,Exit[2]];
integrand[r_?NumericQ] := 2r Exp[-r^2-I phase[r,-3/10,2/5]];
overlap=NIntegrate[integrand[p],{p,0,1,4,8,Infinity},
   WorkingPrecision->19,AccuracyGoal->11,PrecisionGoal->11];
Print["DS-G99p unbounded_overlap=",N[overlap,12]];
If[Abs[overlap-(0.340673416813-0.919259552474 I)]>10^-10,Exit[3]];
Exit[0];
