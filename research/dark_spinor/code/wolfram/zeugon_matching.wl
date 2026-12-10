(* Static S-wave projection in the compact singlet and reduced shell stationarity. *)
integrand = (8 Pi alpha/3)/(massZ^2+2 k^2(1-angle));
analytic = (4 Pi alpha/(3 k^2)) Log[1+4 k^2/massZ^2];
result = Integrate[integrand,{angle,-1,1},Assumptions->massZ>0 && k>0 && alpha>0];
If[FullSimplify[result-analytic,massZ>0 && k>0 && alpha>0] =!= 0 ||
   FullSimplify[Limit[analytic,k->0,Direction->"FromAbove"]-16 Pi alpha/(3 massZ^2),massZ>0] =!= 0,
   Print["DS-B04 FAIL"]; Exit[1]];
strength = analytic /. {alpha->1/10,k->1,massZ->1};
lambda = 5 strength/(2 Pi^2);
gap = Csch[1/lambda];
omega = Simplify[gap^2/lambda - (Sqrt[1+gap^2]-1+gap^2 ArcSinh[1/gap])];
If[Abs[N[ArcSinh[1/gap]-1/lambda]]>10^-12 || N[omega]>=0,
   Print["DS-B05 FAIL"]; Exit[1]];
Print["DS-B04 positive compact-singlet projection and its contact limit: PASS"];
Print["DS-B05 projected-shell stationarity and energy: PASS"];
Print[N[{strength,lambda,gap,gap/50,omega},14]];
