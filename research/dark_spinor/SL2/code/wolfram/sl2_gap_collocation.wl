(* DS-B99b. Rebuild the Rust profile from its saved nodes, then check the
   asymptotic equation with independent Gauss-Legendre integration. *)
file=FileNameJoin[{DirectoryName[$InputFileName],"..","..","results","sl2_gap_collocation_rust.txt"}];
lines=Import[file,"Lines"];
asNumber[s_] := ToExpression[StringReplace[s,RegularExpression["e([+-]?[0-9]+)"]->"*^$1"]];
summary=StringSplit[First[Select[lines,StringStartsQ[#,"gap0 "]&]],{", "," "}];
{a,ratio}=asNumber /@ summary[[{2,4}]];
first=First[FirstPosition[lines,"omega,profile,residual"]];
last=First[FirstPosition[StringStartsQ[#,"infinite_frequency_residual"]& /@ lines,True]];
table=(asNumber /@ StringSplit[#,","]&)/@Take[lines,{first+1,last-1}];
edge=Last[table][[1]];
interpolation=Interpolation[({Log[1+#[[1]]/a],#[[2]]}& /@ table),InterpolationOrder->1];
shape[n_?NumericQ] := If[n<=edge,interpolation[Log[1+n/a]],ratio+(Last[table][[2]]-ratio)(edge/n)^2];
span=ArcSinh[0.1/a];
rule[n_] := Module[{x,d,roots}, 
  roots=N[x/.NSolve[LegendreP[n,x]==0,x,Reals,WorkingPrecision->90],75];
  d=D[LegendreP[n,x],x];
  {N[(1+roots)/2],N[(1/((1-#^2)(d/.x->#)^2)& /@ roots)]}];
moment[nn_] := Module[{z,w,t,theta,energy,xi,nu,g,p},
  {z,w}=rule[nn];
  Sum[
    t=z[[i]]; theta=Pi z[[j]]/2;
    xi=a Sinh[span t^2]; energy=a Cosh[span t^2]; nu=energy Tan[theta];
    g=a shape[nu]; p=Sqrt[4+6 side xi];
    w[[i]] w[[j]] span t (g/a)(nu^2+energy^2)/(nu^2+xi^2+g^2) *
      (0.16 3/Pi^2) (4 Log[2+p]-2 Log[6 xi])/(8 p),
    {i,nn},{j,nn},{side,{-1,1}}]];
Do[Print["Gauss points per direction and asymptotic ratio: ",{n,moment[n]}],{n,{24,48}}];
check=moment[64];
Print["Independent 64-point asymptotic ratio: ",check];
Print["Rust profile asymptotic ratio: ",ratio];
If[!TrueQ[Abs[check-ratio]<0.02],Exit[1]];
