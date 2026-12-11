(* DS-B78: independent infinite-domain quadrature for the subtracted gap. *)
(* Here d is gap divided by chemical potential and x is momentum divided by
   the momentum at the Fermi surface. Rationalizing the vacuum subtraction
   leaves an integrable tail on the full radial domain. *)
gapInt[d_?NumericQ] := NIntegrate[
 (1+d^2-2x^2)/(Sqrt[(x^2-1)^2+d^2](Sqrt[(x^2-1)^2+d^2]+x^2)),
 {x,0,1,Infinity},WorkingPrecision->32,AccuracyGoal->22,PrecisionGoal->22];
gaps=Table[d/.FindRoot[gapInt[d]-Pi k/2,{d,7/10},WorkingPrecision->40,AccuracyGoal->18,PrecisionGoal->18],
 {k,{-1/2,0}}];
Print["DS-B78 gap_over_mu=",N[gaps,14]];

(* DS-B79: close the independent cutoff vacuum saddle using exact primitives. *)
(* The functions i and e integrate respectively the inverse one-particle
   energy and the one-particle energy against the three-dimensional radial
   measure. *)
m=1; copies=3;
i[mass_,cap_] := (cap Sqrt[cap^2+mass^2]-mass^2 ArcSinh[cap/mass])/(4Pi^2);
e[mass_,cap_] := (cap Sqrt[cap^2+mass^2](2cap^2+mass^2)-mass^4 ArcSinh[cap/mass])/(16Pi^2);
crit=1/(2 copies i[m,4]);
coupling=6crit/5;
gap=d/.FindRoot[1/coupling-2 copies i[Sqrt[m^2+d^2],4],
 {d,1},WorkingPrecision->35];
mass=Sqrt[m^2+gap^2];
pot[r_,g_] := gap^2/(2g)-2copies(e[mass,r]-e[m,r]);
expected=-copies gap^4/(8Pi^2);
(* At each radius, reset the quadratic coupling so the gap stays at its
   reference value. The normal vacuum sets the additive energy zero. *)
slopes=Table[(pot[r,1/(2copies i[mass,r])]-pot[r/2,1/(2copies i[mass,r/2])])/Log[2],
 {r,{32,64,128}}];
Print["DS-B79 critical=",N[crit,14]," gap=",N[gap,14]," threshold=",N[2mass,14],
 " delta_potential=",N[pot[4,coupling],14]," cutoff_slopes=",N[slopes,14],
 " predicted_slope=",N[expected,14]];
If[Min[gaps]<=0 || pot[4,coupling]>=0 || Abs[Last[slopes]-expected]>3/1000,Exit[1]];
Exit[0];
