(* DS-B92. Confirm the current spectral factor and identity from
   two independent quasiparticle energies, then integrate it. *)
ep=Sqrt[1+p^2]; em=Sqrt[1+m^2];
cr=1-(1+p m)/(ep em);
cj=1-(-1+p m)/(ep em);
If[FullSimplify[(ep+em)^2 cr-(p-m)^2 cj,Element[{p,m},Reals]]=!=0,Exit[1]];
If[FullSimplify[(p/ep-m/em)(ep+em)-(p-m)cj,Element[{p,m},Reals]]=!=0,Exit[2]];
(* At every shift the integrated static current is a difference of
   translated x/sqrt(1+x^2). Verify the result using its primitive. *)
static[shift_] := Limit[
 (Sqrt[1+(r+shift)^2]-Sqrt[1+(r-shift)^2])/(2 shift),r->Infinity,
 Assumptions->shift>0];
If[static[shift]=!=1,Exit[3]];
(* High-precision Gaussian angle quadrature, with t=sinh(v) for the
   independently adaptive infinite-radial integral truncated at v=12. *)
roots=N[x/.NSolve[LegendreP[40,x]==0,x,Reals,WorkingPrecision->35],28];
gradient=D[LegendreP[40,x],x];
weights=N[1/((1-#^2)(gradient/.x->#)^2)& /@ roots,28];
nodes=(1+roots)/2;
response[v_?NumericQ,w_,a_,angular_] := Module[{t=Sinh[v],p,m,ep,em,s,c,j,weight},
 p=t+w nodes; m=t-w nodes;
 ep=Sqrt[1+p^2]; em=Sqrt[1+m^2]; s=ep+em;
 c=4 (w nodes)^2/(ep em (ep em+1+p m));
 j=1-(p m-1)/(ep em);
 weight=Switch[angular,0,1,1,3 nodes^2,2,3(1-nodes^2)/2];
 Cosh[v] weights.(weight If[angular==0,c s,j 4 a^2/s]/(4 a^2+s^2))];
integrated[w_,a_,mode_] := NIntegrate[response[v,w,a,mode],{v,0,1,4,12},
 WorkingPrecision->25,AccuracyGoal->13,PrecisionGoal->13];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-B92 current projector relation and integrated static current verified"];
Print["w,alpha,K_T_over_K_dia,K_L_over_K_dia,K_L_from_density"];
Do[
 t=integrated[w,a,2]; l=integrated[w,a,1]; check=3 a^2 integrated[w,a,0]/w^2;
 If[Abs[l-check]>10^-11,Exit[4]]; csv[{w,a,t,l,check}],
 {w,{1/5,1,2,4}},{a,{0,1,2}}];
Exit[0];
