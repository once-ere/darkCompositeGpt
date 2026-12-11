(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_vacuum_gradient.wl
   Compare stdout with results/neutral_vacuum_gradient_wolfram.txt. *)
(* Use the previously fixed finite-cutoff saddle. Dressed mass combines the
   bare mass and the neutral pseudoscalar amplitude in quadrature. *)
pref=3/Pi^2;
bare=1/10;
invEnergy[m_] := (Sqrt[1+m^2]-m^2 ArcSinh[1/m])/2;
dressed=z/.FindRoot[invEnergy[z]==4 invEnergy[bare]/5,{z,1/2},WorkingPrecision->35];
s2=dressed^2-bare^2;
(* Compute the two energies at momenta shifted by plus and minus half the
   transferred momentum. The series coefficient of q squared gives the
   spatial response after averaging y squared over the sphere. *)
ep=Sqrt[e^2+q^2/4+r q y];
em=Sqrt[e^2+q^2/4-r q y];
trace=1+(e^2-2 s-q^2/4)/(ep em);
energySum=ep+em;
expr=trace energySum/(energySum^2-t);
coefficient=FullSimplify[SeriesCoefficient[expr,{q,0,2}],e>0 && 0<=t<4e^2];
average=Expand[coefficient] /. y^2->1/3;
eOf[r_] := Sqrt[r^2+dressed^2];
derivative[t0_?NumericQ] := -pref NIntegrate[r^2 Evaluate[average /. {t->t0,s->s2,e->eOf[r]}],
  {r,0,1},WorkingPrecision->25,AccuracyGoal->18];
(* Evaluate the expansion at zero frequency and at the interband pole. Divide
   its spatial coefficient by the frequency-expansion coefficient to obtain
   the dispersion coefficient. *)
pole=4 s2;
zero=derivative[0];
atPole=derivative[pole];
moment=pref NIntegrate[r^2/(eOf[r] (4eOf[r]^2-pole)),{r,0,1},WorkingPrecision->25,AccuracyGoal->18];
If[!TrueQ[zero>0 && atPole>0 && moment>0],Exit[1]];
Print["DS-G64 static_spatial=",N[zero,16]];
Print["DS-G65 pole_gradient=",N[atPole,16]," dispersion_coefficient=",N[atPole/moment,16]];
