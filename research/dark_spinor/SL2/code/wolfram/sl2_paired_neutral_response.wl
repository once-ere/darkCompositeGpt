(* DS-B91. Verify the projector overlaps and Ward identity by exact
   two-by-two multiplication. Then integrate the normalized response. *)
id=IdentityMatrix[2]; t1=PauliMatrix[1]; t3=PauliMatrix[3];
h[x_,d_] := x t3+d t1;
inv[omega_,x_,d_] := I omega id-h[x,d];
ward=inv[omega+nu,xi+delta,d]-inv[omega,xi-delta,d]-(I nu id-2 delta t3);
If[Expand[ward]=!=ConstantArray[0,{2,2}],Exit[1]];
proj[sgn_,x_] := (id+sgn h[x,1]/Sqrt[1+x^2])/2;
energy[x_] := Sqrt[1+x^2];
densityOverlap=Tr[proj[1,t+z].proj[-1,t-z]];
coefficient=FullSimplify[SeriesCoefficient[densityOverlap,{z,0,2}],Element[t,Reals]];
If[FullSimplify[coefficient-1/(1+t^2)^2,Element[t,Reals]]=!=0 ||
 FullSimplify[densityOverlap/.z->0,Element[t,Reals]]=!=0,Exit[2]];
transverseOverlap=Tr[proj[1,t].t3.proj[-1,t].t3];
If[FullSimplify[transverseOverlap-1/(1+t^2),Element[t,Reals]]=!=0,Exit[3]];
(* In the small-q expressions, u=t/Sqrt[1+t^2] maps the infinite
   radial energy to [0,1] after evenness is used. *)
chi[a_] := NIntegrate[(1-u^2)/(1+a^2(1-u^2)),{u,0,1},
 WorkingPrecision->30,AccuracyGoal->22]/3;
para[a_] := NIntegrate[1/(1+a^2(1-u^2)),{u,0,1},
 WorkingPrecision->30,AccuracyGoal->22];
If[Integrate[1-u^2,{u,0,1}]/3!=2/9||1-Integrate[1,{u,0,1}]!=0,Exit[4]];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-B91 alpha,small_w_limit,transverse_fraction"];
Do[csv[{a,chi[a],1-para[a]}],{a,{0,1/2,1,2,4}}];
(* Directly retain the two quasiparticle energies at finite w. *)
(* Apply an independent Gauss-Legendre rule in the smooth angle, and
   adapt only the radial integration after t=sinh(v). *)
roots=N[x/.NSolve[LegendreP[16,x]==0,x,Reals,WorkingPrecision->32],28];
derivative=D[LegendreP[16,x],x];
angleWeights=N[1/((1-#^2) (derivative/.x->#)^2)& /@ roots,28];
angleNodes=(1+roots)/2;
radial[v_?NumericQ,w_,a_] := Module[{t=Sinh[v],plus,minus,ep,em,overlap},
 plus=t+w angleNodes; minus=t-w angleNodes;
 ep=Sqrt[1+plus^2]; em=Sqrt[1+minus^2];
 overlap=4 (w angleNodes)^2/(ep em (ep em+1+plus minus));
 Cosh[v] angleWeights.(overlap (ep+em)/(4 a^2+(ep+em)^2)/w^2)];
finite[w_,a_] := NIntegrate[radial[v,w,a],{v,0,1,4,12},
 WorkingPrecision->24,AccuracyGoal->13,PrecisionGoal->13];
Print["DS-B91 alpha,w,density_divided_by_w_squared"];
Do[csv[{a,w,finite[w,a]}],{a,{0,1}},{w,{1/5,1/100}}];
Exit[0];
