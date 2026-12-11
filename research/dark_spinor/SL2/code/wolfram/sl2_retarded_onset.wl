(* DS-B90. Check a rectangular trial region in energy and Matsubara
   frequency for the all-frequency linear pairing operator. *)
m=3; kf=2; mu=kf^2/(2 m); g2=4/25; zMass2=16/25;
chi0=g2 4 m kf/Pi^2;
shell=1/40; cap=3/25;
pmin=Sqrt[2 m (mu-shell)]; pmax=Sqrt[2 m (mu+shell)];
lower[scale_] := g2/(4 pmax^2) Log[
 ((2 pmin)^2+scale)/((pmax-pmin)^2+scale)];
(* Verify the derivative of the angle-integrated normal response
   with respect to squared positive transfer frequency. *)
primitive=Log[(v+(a+b)^2)/(v+(a-b)^2)]/(2 b);
If[FullSimplify[D[primitive,v]+2 a/((v+(a+b)^2)(v+(a-b)^2)),
 a>0&&b>0&&v>0]=!=0,Exit[1]];
(* Diagonalize the real symmetric two-component lower-bound matrix
   directly, independently of the quadratic formula in the Rust code. *)
l0=lower[chi0]; l1=lower[zMass2+4 cap^2];
eigen=Max[Eigenvalues[{{l0,Sqrt[2] l1},{Sqrt[2] l1,0}}]];
trial[t_] := eigen m pmin/(2 Pi^2) Max[0,
 Tanh[4] Log[shell/(8 t)]-2 shell/(Pi (cap-Pi t))];
ell[t_] := ArcSinh[mu Sqrt[1+2 t/mu]/t];
upper[t_] := 2 g2 kf/(8 Pi^2 mu) (1+ell[t]+ell[t]^2/2);
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-B90 z,temperature,lower_bound,upper_bound"];
Do[With[{t=mu Exp[-z]},csv[{z,t,trial[t],upper[t]}]],{z,10,80,10}];
z0=z/.FindRoot[trial[mu Exp[-z]]==1,{z,SetPrecision[65,32]},
 WorkingPrecision->30];
If[trial[mu Exp[-80]]<=1||upper[mu Exp[-10]]>=1,Exit[2]];
Print["DS-B90 lower_bound_equals_one z=",N[z0,15]," T=",N[mu Exp[-z0],15]];
Exit[0];
