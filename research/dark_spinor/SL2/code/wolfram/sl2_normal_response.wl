(* From dark_spinor/SL2 under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/sl2_normal_response.wl
   Compare stdout with results/sl2_normal_response_wolfram.txt. *)
(* DS-B83: the spin-one representation generates the tree-level color matrix. *)
(* Use the charge-weight order (+1,0,-1). Raising and lowering weights
   together preserves total charge, and indices 3,5,7 select (+,-), (0,0),
   and (-,+). *)
tp=Sqrt[2] {{0,1,0},{0,0,1},{0,0,0}};
tm=Transpose[tp];
t3=DiagonalMatrix[{1,0,-1}];
v=a (KroneckerProduct[tp,tm]+KroneckerProduct[tm,tp])/2+b KroneckerProduct[t3,t3];
sector=v[[{3,5,7},{3,5,7}]];
basis={{1/Sqrt[2],0,1/Sqrt[2]},{0,1,0},{1/Sqrt[2],0,-1/Sqrt[2]}};
split=FullSimplify[basis.sector.Transpose[basis]];
If[split=!= {{-b,Sqrt[2] a,0},{Sqrt[2] a,0,0},{0,0,-b}},Exit[1]];
Print["DS-B83 neutral_matrix=",split," eigenvalues_at_q_0_8=",
 N[Sort[Eigenvalues[split/.{a->1/8,b->1/4}]],14]];

(* DS-B84: integrate the angular contributions analytically, then integrate p. *)
(* The occupied momenta lie in Fermi spheres of radius kf. There are two
   charged adjoint weights per species and two species; the factor pref
   already accounts for spin. *)
mf=3; kf=2; coupling=2/5; charged=4;
pref=coupling^2 charged/Pi^2;
diam=pref kf^3/(3mf);
(* In the polar integral set the recoil energy to a and its angular
   coefficient to b. The primitive integrates the transverse weight
   1-(z-a)^2/b^2 with z the transferred energy. *)
logPart[z_,nu_] := Log[z^2+nu^2]/2;
primitive[z_,a_,b_,nu_] := ((1-a^2/b^2)logPart[z,nu]
 -(z^2/2-nu^2 logPart[z,nu])/b^2+2a (z-nu ArcTan[z/nu])/b^2);
derivativeResidual=FullSimplify[D[primitive[z,a,b,nu],z]-
 (1-(z-a)^2/b^2) z/(z^2+nu^2),{b>0,nu>0}];
If[derivativeResidual=!=0,Exit[4]];
j0[p_,q_,nu_] := Module[{aa=q^2/(2mf),bb=p q/mf},
 (logPart[aa+bb,nu]-logPart[aa-bb,nu])/bb];
j2[p_,q_,nu_] := Module[{aa=q^2/(2mf),bb=p q/mf},
 (primitive[aa+bb,aa,bb,nu]-primitive[aa-bb,aa,bb,nu])/bb];
(* Calculate density and transverse current from radial quadratures. The
   longitudinal reduction uses z^3/(z^2+nu^2)=z-nu^2 z/(z^2+nu^2) and adds
   the diamagnetic term. *)
polar[q_,nu_] := Module[{chi,kt,kl,aa=q^2/(2mf)},
 chi=pref NIntegrate[p^2 j0[p,q,nu],{p,0,kf},WorkingPrecision->30];
 kt=diam-pref NIntegrate[p^4 j2[p,q,nu]/(2mf^2),{p,0,kf},WorkingPrecision->30];
 kl=diam-pref NIntegrate[p^2(2aa-nu^2 j0[p,q,nu])/q^2,{p,0,kf},WorkingPrecision->30];
 {nu,chi,kt,1/(q^2+chi),1/(nu^2+q^2+kt),kl-nu^2 chi/q^2}];
dynamic=Table[polar[4/5,nu],{nu,{1/10,3/10,3/5}}];
If[Max[Abs[dynamic[[All,6]]]]>10^-20,Exit[2]];
q=4/5;
(* For zero frequency use the angular principal value, then split the radial
   quadrature at its integrable logarithm p=q/2. *)
js[p_] := mf Log[(p+q/2)/Abs[p-q/2]]/(p q);
static={pref NIntegrate[p^2 js[p],{p,0,q/2,kf},WorkingPrecision->28],
 diam-pref NIntegrate[p^4((1-q^2/(4p^2))js[p]+mf/p^2)/(2mf^2),
   {p,0,q/2,kf},WorkingPrecision->28]};
small={pref mf kf,0};
(* With momentum along the third spatial axis, contract the Euclidean tensor
   with (nu,0,0,q). The analytic zero checks charge conservation in this
   normal-state convention. *)
wardTensor={{chi,0,0,-nu chi/qq},{0,kt,0,0},{0,0,kt,0},
 {-nu chi/qq,0,0,nu^2 chi/qq^2}};
ward=Simplify[{nu,0,0,qq}.wardTensor];
If[ward=!= {0,0,0,0},Exit[3]];
Print["DS-B84 static_at_q_0_8=",N[static,14]," static_limit=",N[small,14],
 " dynamic=",N[dynamic,14]," exact_ward=",ward];
Exit[0];
