(* DS-B54 and DS-B55: independent Hermitian eigensystem and closure residual. *)
hop=.15; level=.25; q=.4; d=.226186658554;
ham[x_?NumericQ]:={{x,0.,hop,0.},{0.,-x,0.,-hop},
                  {hop,0.,level,d},{0.,-hop,d,-level}};
eig[x_?NumericQ]:=SortBy[Transpose[Eigensystem[ham[x]]],First];
omega={0.,.25,.5,1.,2.}; weights={.20,.25,.25,.20,.10};
pi=ConstantArray[0.,5]; amp=0.; pairing=0.; ward=0.; 
Do[
  x=-1.+(2 i-1)/64.;
  pairing += Total[(#[[2,3]] #[[2,4]]&)/@eig[x][[3;;4]]]/64.;
  Do[
    y=-1.+(2 j-1)/26.;
    plus=eig[x+q y/2][[3;;4]]; minus=eig[x-q y/2][[1;;2]];
    Do[
      {ep,p}=up; {em,m}=down; en=ep-em;
      u=p.m; jl=y (p[[1]] m[[1]]-p[[2]] m[[2]]);
      ward=Max[ward,Abs[q jl-en u]];
      amp += u (p[[3]] m[[4]]+p[[4]] m[[3]])/(en*64*26);
      pi += u^2 en/(en^2+omega^2)/(64*26),
      {up,plus},{down,minus}],
    {j,26}],
  {i,64}];
coupling=.60+.35 weights.(q^2/(q^2+6 pi));
If[Abs[d-coupling pairing]>3 10^-5 || Abs[pi[[1]]-.373010537094]>3 10^-4 ||
    ward>10^-12 || Abs[amp]>10^-12,Exit[1]];
Print["DS-B54 independent_stationarity_residual=",d-coupling pairing];
Print["DS-B55 independent_pi0=",pi[[1]]," ward=",ward," amplitude_charge=",amp];

(* DS-B56: amputate the full block Ward identity through the auxiliary orbital. *)
id=IdentityMatrix[2]; tau3=DiagonalMatrix[{1,-1}]; tau1={{0,1},{1,0}};
t=hop tau3;
aux[z_]:=Inverse[z id-level tau3-d tau1];
ginv[z_,x_]:=z id-x tau3-t.aux[z].t;
zp=.21+.42 I; zm=-.11+.17 I; xp=.16; xm=-.07;
vertex=id+t.aux[zp].aux[zm].t;
delta=(zp-zm) vertex-(xp-xm) tau3-(ginv[zp,xp]-ginv[zm,xm]);
If[Max[Abs[Flatten[delta]]]>10^-12,Exit[1]];
pole=eig[hop^2 level/(level^2+d^2)][[3,1]];
If[Abs[pole-.037776012978]>10^-10,Exit[1]];
Print["DS-B56 schur_vertex_residual=",Max[Abs[Flatten[delta]]]," pole=",pole];
piRet=0.;
Do[
  x=-1.+(2 i-1)/256.;
  Do[
    y=-1.+(2 j-1)/65.;
    plus=eig[x+q y/2][[3;;4]]; minus=eig[x-q y/2][[1;;2]];
    Do[en=up[[1]]-down[[1]]; u=up[[2]].down[[2]];
       piRet += u^2 en/(en^2-(.2+.015 I)^2)/(256*65),
       {up,plus},{down,minus}],
    {j,65}],
  {i,256}];
ratioRet=q^2/(q^2+6 piRet);
If[Im[piRet]<=0 || Im[ratioRet]>=0, Exit[1]];
Print["DS-B57 independent_retarded_pi=",piRet," ratio=",ratioRet];
