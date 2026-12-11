(* DS-B52. Eliminate a single phase field with Ward-selected contacts. *)
raw = {{d00,d0l},{d0l,dll}};
mix = {b0,bl};
v = {z,-q};
relations = {d0l->(z d00-b0)/q,
             dll->(z (z d00-b0)/q-bl)/q, p->z b0-q bl};
If[!TrueQ[FullSimplify[(v.(raw-Outer[Times,mix,mix]/p)/.relations)=={0,0},
       Assumptions->q!=0 && z b0-q bl!=0]],Exit[1]];
q0 = FullSimplify[d00-(z d00)^2/(z^2 d00), Assumptions->z!=0 && d00!=0];
If[q0=!=0,Exit[1]];
Print["DS-B52 exact_phase_restored_Ward=True exact_homogeneous_density_zero=True"];

(* DS-B53. Independently integrate the scalar phase inverse in dimensionless
   constant-gap variables, avoiding the cancellation of the large contact. *)
umax=ArcSinh[.02/.000482919965];
integrand[u_?NumericQ,y_?NumericQ,z_?NumericQ,q_?NumericQ] := Module[
    {xi=Sinh[u],xp,xm,ap,am,energy,density,current,phase},
    xp=xi+q y/2; xm=xi-q y/2;
    ap=ArcTan[xp,1.]/2; am=ArcTan[xm,1.]/2;
    energy=Sqrt[1+xp^2]+Sqrt[1+xm^2];
    density=-Sin[ap+am]; current=y Sin[ap-am]; phase=-2 Cos[ap-am];
    Cosh[u] phase (z^2 density-q current energy)/(energy^2-z^2)
];
phase[z_?NumericQ,q_?NumericQ] := 2 NIntegrate[integrand[u,y,z,q],{u,0,umax},{y,0,1},
     AccuracyGoal->9,PrecisionGoal->7,Method->{"GlobalAdaptive","SymbolicProcessing"->0}];
root[q_?NumericQ] := z /. FindRoot[phase[z,q]==0.,{z,q*.57,q*.58},AccuracyGoal->8];
pole=root[.3]; speed=root[.05]/.05;
If[Max[Abs[{pole-.172853500467,speed-.577298149776}]]>5 10^-5,Exit[1]];
Print["DS-B53 wolfram_continuum_angular_pole_q03=",pole," small_q_speed_over_vf=",speed];
