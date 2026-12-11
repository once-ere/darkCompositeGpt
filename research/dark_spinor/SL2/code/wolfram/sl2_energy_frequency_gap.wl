(* DS-B99d. Reconstruct the stored two-dimensional gap and independently
   integrate the pure Coulomb limit at two outgoing shell energies. *)
file=FileNameJoin[{DirectoryName[$InputFileName],"..","..","results","sl2_energy_frequency_gap_rust.txt"}];
lines=Import[file,"Lines"];
number[t_] := ToExpression[StringReplace[t,RegularExpression["e([+-]?[0-9]+)"]->"*^$1"]];
base=number[Last[StringSplit[First[Select[lines,StringStartsQ[#,"gap0 "]&]]]]];
start=First[FirstPosition[lines,"profile_energy,profile_frequency,profile_ratio"]];
convert[line_] := Module[{parts=StringSplit[line,","]},
  {number[parts[[1]]],If[parts[[2]]==="inf",Infinity,number[parts[[2]]]],number[parts[[3]]]}];
table=convert /@ Select[Drop[lines,start],StringLength[#]>0&];
group=GatherBy[table,First];
energy=#[[1,1]]& /@ group;
coord=ArcSinh[energy/base];
limits=#[[-1,3]]& /@ group;
edge=group[[1,-2,2]];
interpolants=Map[Interpolation[({Log[1+#[[2]]/base],#[[3]]}& /@ Most[#]),InterpolationOrder->1]&,group];
row[i_,n_] := If[n<=edge,interpolants[[i]][Log[1+n/base]],
  limits[[i]]+(group[[i,-2,3]]-limits[[i]])(edge/n)^2];
ratio[e_,n_] := Module[{u=ArcSinh[e/base],i,t},
  i=Clip[Length[Select[coord,#<=u&]],{1,Length[coord]-1}];
  t=(u-coord[[i]])/(coord[[i+1]]-coord[[i]]);
  (1-t) row[i,n]+t row[i+1,n]];
rule[n_] := Module[{x,roots,d},
  roots=N[x/.NSolve[LegendreP[n,x]==0,x,Reals,WorkingPrecision->70],50];
  d=D[LegendreP[n,x],x];
  {N[(1+roots)/2],N[(1/((1-#^2)(d/.x->#)^2)& /@ roots)]}];
span=ArcSinh[0.1/base];
run[xo_,nn_] := Module[{z,w,t,ang,xi,nu,r,l,e,k,p,lo,hi,points},
  {z,w}=rule[nn];
  points=Sort[DeleteDuplicates[Join[{0.},Sqrt[ArcSinh[Abs[Join[energy,{xo}]]/base]/span]]]];
  k=Sqrt[4+6 xo];
  Sum[
    lo=points[[h]]; hi=points[[h+1]]; t=lo+(hi-lo)z[[i]];
    xi=side base Sinh[span t^2]; e=base Cosh[span t^2];
    ang=Pi z[[j]]/2; nu=e Tan[ang]; r=ratio[xi,nu]; p=Sqrt[4+6 xi];
    l=4 Log[k+p]-2 Log[6 Abs[xi-xo]];
    (hi-lo)w[[i]]w[[j]] span t r (nu^2+e^2)/(nu^2+xi^2+(base r)^2) *
      (0.16 3/Pi^2) l/(4 k p),
    {h,Length[points]-1},{i,nn},{j,nn},{side,{-1,1}}]];
Do[
  idx=First[Ordering[Abs[energy-xo],1]];
  target=limits[[idx]];
  check=run[xo,32];
  If[!TrueQ[Abs[check-target]<0.06],Exit[1]];
  Print["Outgoing energy, stored ratio, Gauss Coulomb ratio: ",N[{xo,target,check},12]],
  {xo,{0.,0.012}}];
