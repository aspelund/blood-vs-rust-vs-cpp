import Model
open Model
def main : IO Unit := do
  for (id,i,j) in scan [[97],[97,97],[97],[98,97]] [98,97,97,97] do
    IO.println s!"m {id} {i} {j}"
  for n in [:32] do IO.println s!"a {ah (List.range n)}"
  for n in [:32] do IO.println s!"f {fx (List.range n)}"
  let low : Int := -(2^63)
  let high : Int := 2^63-1
  let mut t : Table := []
  for (k,v) in [(low,2^64-1),(1,3),(-1,4),(1,7),(high,8),(0,9)] do
    IO.println s!"i {lookup t k}"
    t := put t k v
  for k in [4,1,-1,low] do IO.println s!"g {lookup t k}"
  for k in [0,0,1] do
    IO.println s!"r {lookup t k}"
    t := erase t k
  for (k,v) in walk t do IO.println s!"w {k} {v}"
