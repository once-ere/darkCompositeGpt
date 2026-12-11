(* DS-G97k. Exact tree gauge for two adjacent squares, then a Bessel
   evaluation of the conditional two-face partition integral. *)
id=IdentityMatrix[2];
edges={{1,2},{2,3},{1,4},{2,5},{3,6},{4,5},{5,6}};
(* Choose different determinant-one transformations from the Rust run.
   A shear and a diagonal boost need not commute. All entries are rational. *)
up[x_] := {{1,x},{0,1}};
down[x_] := {{1,0},{x,1}};
boost[x_] := DiagonalMatrix[{x,1/x}];
links={up[1/4],boost[6/5],down[1/3],up[-2/5],boost[3/4],down[2/3],up[1/2]};
reduce[matrices_] := Module[{frames=ConstantArray[id,6],x,y},
 Do[{x,y}=edges[[j]];frames[[y]]=frames[[x]].matrices[[j]],{j,5}];
 {frames,Table[{x,y}=edges[[j]];
   frames[[x]].matrices[[j]].Inverse[frames[[y]]],{j,7}]}];
{treeFrame,rooted}=reduce[links];
If[rooted[[1;;5]]=!=ConstantArray[id,5],Exit[1]];
(* A real spin matrix acts by congruence on a symmetric matrix representing
   a vector in the invariant time, first-space, third-space subspace. *)
herm[{t_,x_,z_}] := {{t+z,x},{x,t-z}};
vec[a_] := {Tr[a]/2,a[[1,2]],(a[[1,1]]-a[[2,2]])/2};
act[a_,n_] := vec[a.herm[n].Transpose[a]];
metric=DiagonalMatrix[{1,-1,-1}];
normals=Table[act[up[j/6],{1,0,0}],{j,6}];
new=MapThread[act,{treeFrame,normals}];
invariant[ns_,us_] := Table[
 With[{x=edges[[j,1]],y=edges[[j,2]]},ns[[x]].metric.act[us[[j]],ns[[y]]]],
 {j,7}];
If[invariant[normals,links]=!=invariant[new,rooted],Exit[2]];
local=Table[boost[(j+6)/7].down[j/12],{j,6}];
gauged=Table[With[{x=edges[[j,1]],y=edges[[j,2]]},
 local[[x]].links[[j]].Inverse[local[[y]]]],{j,7}];
If[Last[reduce[gauged]]=!=(local[[1]].#.Inverse[local[[1]]]& /@ rooted),Exit[3]];
outer=links[[1]].links[[2]].links[[5]].Inverse[links[[7]]].
 Inverse[links[[6]]].Inverse[links[[3]]];
If[outer=!=Inverse[rooted[[7]]].Inverse[rooted[[6]]] ||
 outer===Inverse[rooted[[6]]].Inverse[rooted[[7]]],Exit[4]];
Print["DS-G97k exact tree identities, ordered outer boundary, and link damping invariance"];
(* Two face integrals have the same positive angular average and
   independent chord Haar measures. Five tree weights are exp(-epsilon). *)
gamma=7/10;
one[e_] := (BesselK[0,e]-BesselK[0,Sqrt[e^2+4 gamma^2]])/(2 gamma^2);
Print["epsilon,log_squared_scaled_two_cell_integral,limit"];
Do[row={e,Exp[-5 e] one[e]^2/Log[1/e]^2,1/(4 gamma^4)};
 Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]],
 {e,{1/10,1/100,1/1000,1/10000,1/1000000}}];
Exit[0];
