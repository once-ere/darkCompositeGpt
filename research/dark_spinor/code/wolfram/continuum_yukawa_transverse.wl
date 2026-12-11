(* DS-B74. From the repository root, run the two lines below.
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script research/dark_spinor/code/wolfram/continuum_yukawa_transverse.wl
   Compare stdout with continuum_yukawa_transverse_wolfram.txt in research/dark_spinor/results. *)
(* Independent quadrature and symbolic kernel for straight Wilson paths. *)
ClearAll["Global`*"];
mu=0.7356548841607255; mf=3.; kf=Sqrt[2 mf mu]; couplings={{4.2,1.},{0.15,0.5}};
gauss[n_Integer] := Module[{off,xx,ev},
 off=N[Table[i/Sqrt[4 i^2-1],{i,n-1}]];
 {xx,ev}=Eigensystem[DiagonalMatrix[off,1]+DiagonalMatrix[off,-1]];
 {(xx+1)/2,ev[[All,1]]^2}];
(* Split at the Fermi momentum and map the remaining radial half-line.
   These independent Gauss–Legendre grids control the quadrature without a
   finite outer radius. *)
radial[n_Integer] := Module[{x,w,p},
 {x,w}=gauss[n]; p=Join[kf x,kf+x/(1-x)];
 {p, Join[kf w,w/(1-x)^2] p^2/(2 Pi^2)}];
{pp,ww}=radial[155]; xi=pp^2/(2mf)-mu;
form=Sum[couplings[[j,1]] Log[((k+p)^2+couplings[[j,2]]^2)/
    ((k-p)^2+couplings[[j,2]]^2)]/(4 k p),{j,2}];
potential[k0_?NumericQ,p0_?NumericQ]:=Evaluate[form/.{k->k0,p->p0}];
(* Solve the gap once in the absence of the probe and construct the
   anomalous source for differentiating the prescribed profile. *)
matrix=Developer`ToPackedArray[Outer[potential,pp,pp]];
gap=Developer`ToPackedArray[0.35/(1+(pp/6)^2)];
Do[next=matrix.(ww gap/(2 Sqrt[xi^2+gap^2])); residual=Max[Abs[gap-next]];
 If[residual<2 10^-12,Break[]]; gap=next,{650}];
source=ww gap/(2 Sqrt[xi^2+gap^2]);
If[residual>=2 10^-12,Exit[1]];

(* Independent algebra: off-diagonal element between real BdG eigenvectors. *)
up[a_] := {Cos[a/2],Sin[a/2]};
down[a_] := {-Sin[a/2],Cos[a/2]};
insert=-v IdentityMatrix[2]+w I PauliMatrix[2];
projection=FullSimplify[up[aa].insert.down[bb] + v Sin[(aa-bb)/2]-w Cos[(aa-bb)/2]];
orders=Range[0,8,2];
t0=Table[Integrate[(t+s)^r-(t-s)^r,{s,0,1/2},{t,0,1/2}],{r,orders}];
t1=Table[Integrate[(3z-1) z^r,{z,0,1/2}]+Integrate[(1-z) z^r,{z,1/2,1}],{r,orders}];
Print["DS-B74 spectral_matrix_residual=",projection," triangle_kernel_residuals=",t0-t1];
If[projection=!=0 || t0=!=t1,Exit[2]];

(* Differentiate the Yukawa potential analytically before applying the gap
   quadrature, then interpolate the resulting amplitude and derivatives for
   the path integrals. *)
derivatives={form,D[form,k],D[form,{k,2}]};
at[k0_?NumericQ] := (derivatives /. {k->k0,p->pp}).source;
tab=Join[N[Range[1,3000]/100],N[Table[30 Exp[j/24],{j,1,250}]]];
samples=Transpose[at /@ tab];
ifs=Table[Interpolation[Transpose[{tab,samples[[j]]}],InterpolationOrder->3],{j,3}];
gval[r_?NumericQ] := If[r<.01, at[.01][[1]], ifs[[1]][r]];
gp[r_?NumericQ] := If[r<.01, r ifs[[3]][.01], ifs[[2]][r]];
gpp[r_?NumericQ] := If[r<.01, ifs[[3]][.01], ifs[[3]][r]];
{ks,dk}=radial[130]; {us,du}=gauss[76]; {ts,dt}=gauss[16];
half=ts/2; th2=(1+ts)/2;
q=.8; om=.6;
(* Accumulate density, the interband current with each insertion
   prescription, and the quadratic pairing insertion. Combine those terms
   only after integrating both angles and radii. *)
actual={0.,0.,0.,0.};
Do[
 mom=ks[[i]]; xx=mom^2/(2mf)-mu; gg=gval[mom]; en=Sqrt[gg^2+xx^2];
 density=If[xx>0,gg^2/(en(en+xx)),1-xx/en];
 actual[[1]]+=dk[[i]] density;
 Do[
  zz=mom us[[j]]; ax=mom^2(1-us[[j]]^2);
  mod[z_] := Sqrt[ax+(zz+q z)^2];
  dw[z_] := gp[mod[z]]/mod[z];
  d2[z_] := With[{r=mod[z]},gpp[r] ax/(2r^2)+gp[r]/r (1-ax/(2r^2))];
  wh=(dt.((dw /@ half)-(dw /@ (-half))))/2;
  hpair[z_] := d2[z]+d2[-z];
  dsec=-(dt.((3half-1)(hpair /@ half))+dt.((1-th2)(hpair /@ th2)))/2;
  kp=mod[.5]; km=mod[-.5]; xp=kp^2/(2mf)-mu; xm=km^2/(2mf)-mu;
  dp=gval[kp]; dm=gval[km]; ep=Sqrt[xp^2+dp^2]; em=Sqrt[xm^2+dm^2]; tot=ep+em;
  angle=(ArcTan[xp,dp]-ArcTan[xm,dm])/2;
  base=-Sin[angle]/mf;
  (* Trace for the forward interband insertion, times the conjugate reverse. *)
  with=base+wh Cos[angle];
  weight=dk[[i]] du[[j]];
  spec=weight ax tot/(tot^2+om^2);
  actual[[2]]+=spec base^2;
  actual[[3]]+=spec with^2;
  actual[[4]]-=weight gg/en dsec;
 ,{j,Length[us]}],{i,Length[ks]}];
kt=actual[[1]]/mf-actual[[3]]+actual[[4]];
prop=1/((q^2+(om/4)^2)/(4 Pi .15)+kt);
Print["DS-B74 n_bare_gauged_seagull=",actual," K_T=",kt," D_T=",prop];
If[Abs[kt-.091242475702]>7 10^-5 ||
   Abs[actual[[4]]-.000004791499]>10^-7 || Abs[prop-2.258816853792]>4 10^-4, Exit[3]];
Exit[0];
