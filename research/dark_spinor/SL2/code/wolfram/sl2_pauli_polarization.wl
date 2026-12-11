(* DS-B87. Prove the general-momentum trace and the two cutoff formulas,
   then independently integrate the remaining Feynman parameter. *)
id2=IdentityMatrix[2]; id4=IdentityMatrix[4]; z2=ConstantArray[0,{2,2}];
gamma=Prepend[Table[ArrayFlatten[{{z2,I PauliMatrix[j]},
 {-I PauliMatrix[j],z2}}],{j,3}],ArrayFlatten[{{id2,z2},{z2,-id2}}]];
slash[p_] := p.gamma;
numerator[p_] := m id4-I slash[p];
vertex[q_,coupling_] := I gamma[[2]]+
 coupling (gamma[[2]].slash[q]-slash[q].gamma[[2]])/2;
q={q0,0,q2,q3}; p={p0,p1,p2,p3}; u=q.q;
trace[coupling_] := Tr[numerator[p+q].vertex[q,coupling].
 numerator[p].vertex[-q,coupling]];
(* Before angle integration all loop components are independent. Compare
   the full matrix trace, including the linear interference in c. *)
expected=4 u (-2 m c+c^2 (m^2+2 p1^2+
 2 ((p+q).q) (p.q)/u-(p+q).p));
If[Together[trace[c]-trace[0]-expected]=!=0,Print["General trace residual: ",Factor[trace[c]-trace[0]-expected]];Exit[1]];
(* With k=P+xQ the rotational average of any k_i^2 is k^2/4.
   Terms odd in k are zero. The radial kernels include both angular
   integration and the Euclidean momentum measure. *)
assumptions=cap>0&&d>0;
radialSharp=2 Integrate[r^3/(r^2+d)^2,{r,0,cap},Assumptions->assumptions];
radialSmooth=2 Integrate[
 r^3 (1/(r^2+d)^2-1/(r^2+d+cap^2)^2),{r,0,Infinity},Assumptions->assumptions];
sharp=Log[1+cap^2/d]-cap^2/(cap^2+d);
smooth=Log[1+cap^2/d];
If[FullSimplify[radialSharp-sharp,assumptions]=!=0 ||
 FullSimplify[radialSmooth-smooth,assumptions]=!=0,Exit[2]];
(* Fixed-momentum subtraction conditions are imposed on the scalar
   form factor rather than directly on its transverse tensor. *)
a=m^2 c^2-2 m c; b=x (1-x); zeta=m^2+b v;
subtraction[profile_] := Module[{expr},
 expr=(a-c^2 b v) (profile/.d->zeta);
 FullSimplify[expr-(expr/.v->0)-v(D[expr,v]/.v->0),
  m>0&&v>=0&&0<=x<=1&&cap>0&&Element[c,Reals]]];
finite=-(a-c^2 b v) Log[1+b v/m^2]+a b v/m^2;
If[FullSimplify[{finite,D[finite,v]}/.v->0,m>0]=!={0,0},Exit[3]];
Print["DS-B87 four-momentum trace and radial kernels exactly verified"];
(* The cross-check compares the two profiles for finite cutoff and the
   cutoff-removed form at independent samples in squared transfer v. *)
s1=subtraction[sharp]; s2=subtraction[smooth];
value[expr_,v0_,c0_,cap0_] := NIntegrate[
 Evaluate[(expr/(4 Pi^2))/.{m->3,v->v0,c->c0,cap->cap0}],
 {x,0,1},WorkingPrecision->24,AccuracyGoal->15,PrecisionGoal->15];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["cutoff,raw_sharp_at_4,subtracted_sharp_at_4,subtracted_smooth_at_4,continuum_at_4"];
Do[csv[{cut,value[(a-c^2 b v)(sharp/.d->zeta),4,1/4,cut],
 value[s1,4,1/4,cut],value[s2,4,1/4,cut],value[finite,4,1/4,cut]}],
 {cut,{4,8,16,32,64,128}}];
Print["u,form_factor_c_1_8,form_factor_c_1_4"];
Do[csv[{v0,value[finite,v0,1/8,0],value[finite,v0,1/4,0]}],
 {v0,{0,1/4,1/2,1,2,4,8,16}}];
Exit[0];
