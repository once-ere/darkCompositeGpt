(* DS-B71, DS-B72, and DS-B73. From the repository root, run the two lines below.
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script research/dark_spinor/code/wolfram/continuum_yukawa_gap.wl
   Compare stdout with continuum_yukawa_gap_wolfram.txt in research/dark_spinor/results. *)
(* Independent Gauss--Legendre Nyström solve and gauged nonlocal pair insertions. *)
ClearAll["Global`*"];
mu=0.7356548841607255; mass=3.; kf=Sqrt[2 mass mu]; channels={{4.2,1.},{0.15,0.5}};
count=155;
(* The symmetric Jacobi matrix for Legendre polynomials gives the
   Gauss–Legendre nodes and weights; map them to the two radial intervals. *)
off=N[Table[i/Sqrt[4 i^2-1],{i,count-1}]];
jac=DiagonalMatrix[off,1]+DiagonalMatrix[off,-1];
{roots,vectors}=Eigensystem[jac];
x=(roots+1)/2; wx=vectors[[All,1]]^2;
points=Join[kf x,kf+x/(1-x)];
measure=Join[kf wx,wx/(1-x)^2] points^2/(2 Pi^2);
ks=Developer`ToPackedArray[points]; wm=Developer`ToPackedArray[measure];
xi=Developer`ToPackedArray[ks^2/(2mass)-mu];
form=Sum[channels[[j,1]] Log[((k+p)^2+channels[[j,2]]^2)/((k-p)^2+channels[[j,2]]^2)]/(4 k p),{j,2}];
formPrime=D[form,k];
coupling[k0_?NumericQ,p0_?NumericQ] := Evaluate[form/.{k->k0,p->p0}];
(* Apply the sampled angular Yukawa interaction to the anomalous density.
   Quadrature weights include the three-dimensional radial measure. *)
matrix=Developer`ToPackedArray[Outer[coupling,ks,ks]];
gap=Developer`ToPackedArray[0.35/(1+(ks/6)^2)];
input[d_] := wm d/(2 Sqrt[xi^2+d^2]);
Do[next=matrix.input[gap]; res=Max[Abs[gap-next]];
   If[res<2 10^-12,Break[]]; gap=next,{it,650}];
curve[k0_?NumericQ] := ((form /. {k->k0,p->ks}).input[gap]);
slope[k0_?NumericQ] := ((formPrime /. {k->k0,p->ks}).input[gap]);
(* At positive temperature linearize about zero gap. A power iteration
   finds the positive leading eigenvalue for the critical temperature
   equation. *)
power[t_?NumericQ] := Module[{w=wm Tanh[Abs[xi]/(2t)]/(2Abs[xi]),v,y,scale},
  v=ConstantArray[1.,Length[ks]];
  Do[y=matrix.(w v);scale=Max[Abs[y]];y=y/scale;
     If[Max[Abs[y-v]]<10^-12,Return[scale,Module]];v=y,{180}]; scale];
eigen=power[0.045];
tcrit=t/.FindRoot[power[t]-1,{t,0.011,0.014},AccuracyGoal->10];
Print["DS-B71 Gauss_legendre_gap_kF=",curve[kf]," gap_residual=",res,
  " eigen_T045=",eigen," Tc=",tcrit];
If[!NumericQ[tcrit] || res>=2 10^-12 || Abs[curve[kf]-.021924868499]>10^-6 ||
   Abs[tcrit-.012419302621]>2 10^-7,Exit[1]];

(* Resolve the path derivative into transverse and longitudinal components
   at the selected angled external momentum. The path dependence affects
   the transverse comparison. *)
kx=kf/Sqrt[2]; kz=kx; q=.8;
grad[which_,z_] := With[{r=Sqrt[kx^2+z^2]}, slope[r] If[which==1,kx,z]/r];
link[which_,t_?NumericQ] := grad[which,kz+t q]-grad[which,kz-t q];
straight=NIntegrate[link[1,t],{t,0,1/2},AccuracyGoal->11];
bent=link[1,1/2]/2;
longitudinal=NIntegrate[link[2,t],{t,0,1/2},AccuracyGoal->11];
check=q longitudinal-(curve[Sqrt[kx^2+(kz+q/2)^2]]+curve[Sqrt[kx^2+(kz-q/2)^2]]-
   2 curve[kf]);
mirror=FullSimplify[(kxSymbol h[Sqrt[kxSymbol^2+y^2]]/Sqrt[kxSymbol^2+y^2]-
    kxSymbol h[Sqrt[kxSymbol^2+(-y)^2]]/Sqrt[kxSymbol^2+(-y)^2])];
Print["DS-B72 straight_transverse=",straight," bent_transverse=",bent,
   " Ward_residual=",check," mirror_residual=",mirror];
If[Abs[straight-(-.000298783700)]>10^-7 || Abs[bent-(-.000542376230)]>10^-7 ||
   Abs[check]>10^-10 || mirror=!=0,Exit[2]];
filling=MapThread[If[#2>0,#1^2/(Hypot[#1,#2] (Hypot[#1,#2]+#2)),1-#2/Hypot[#1,#2]]&,{gap,xi}];
(* Use a two-term square root on kernels without a Hypot built-in. *)
filling=filling /. Hypot[aa_,bb_] :> Sqrt[aa^2+bb^2];
density=wm.filling;
pos=(IdentityMatrix[2]+ss PauliMatrix[1]+tt PauliMatrix[3])/2;
uniformOverlap=Together[Expand[Tr[pos.(IdentityMatrix[2]-pos)]]/.tt^2->1-ss^2];
uniformWilson=FullSimplify[Integrate[zz,{ii,0,1/2}]+Integrate[zz,{ii,0,-1/2}]];
Print["DS-B73 density=",density," stiffness=",density/mass,
   " screening_mass_squared=",4 Pi (3/20) density/mass,
   " interband_overlap=",uniformOverlap," uniform_Wilson=",uniformWilson];
If[uniformOverlap=!=0 || uniformWilson=!=0 || !NumericQ[density] || Abs[density-.313241626313]>3 10^-6,Exit[3]];
Exit[0];
