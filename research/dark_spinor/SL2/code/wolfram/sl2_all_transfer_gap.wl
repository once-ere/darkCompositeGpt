(* DS-B99a. Independent adaptive integration of the asymptotic Coulomb
   condition, using the low-gap amplitude of the finest Rust mesh. *)
a=1225314610194/10^24;
r=1701135015857/10^12;
lambda=3/500;
coupling=(4/25) (3/Pi^2);
span=ArcSinh[(1/10)/a];
gap[n_] := a (1+r n^2/(lambda^2+n^2));
(* The t-squared map resolves the radial logarithm. The tangent maps
   all positive internal frequency, with reflection giving both signs. *)
kernel[t_?NumericQ,theta_?NumericQ,sign_] := Module[{u,xi,e,nu,g,p},
  u=span t^2; xi=a Sinh[u]; e=a Cosh[u]; nu=e Tan[theta]; g=gap[nu];
  p=Sqrt[4+6 sign xi];
  (2 span t/Pi) (g/a) (nu^2+e^2)/(nu^2+xi^2+g^2) *
     coupling (4 Log[2+p]-2 Log[6 xi])/(8 p)];
limit=Total[(NIntegrate[kernel[t,angle,#],{t,0,1},{angle,0,Pi/2},
  WorkingPrecision->26,AccuracyGoal->8,PrecisionGoal->8,
  Method->{"GlobalAdaptive","SymbolicProcessing"->0}]&)/@{-1,1}];
If[Abs[limit-1-r]>0.02,Exit[1]];
Print["Finest Rust reference amplitude: ",N[a,15]];
Print["Independently integrated asymptotic ratio: ",N[limit,12]];
Print["Finest Rust trial asymptotic ratio: ",N[1+r,12]];
Print["Asymptotic residual at the finest Rust profile: ",N[limit-1-r,9]];
