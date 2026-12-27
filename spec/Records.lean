import Model
open Model
-- A simple independent line protocol for replay. Signed map keys are offset by 2^63.
abbrev Cursor := StateM (List Nat)
def nextN : Cursor Nat := do
  let l ← get
  set l.tail
  return l.head!
def takeN (n : Nat) : Cursor Bytes := do
  let l ← get
  set (l.drop n)
  return l.take n
def readKey : Cursor Int := do return Int.ofNat (← nextN) - 2^63
def readBytes : Cursor Bytes := do takeN (← nextN)
def manyN {α : Type} (f : Cursor α) : Cursor (List α) := do
  (List.range (← nextN)).mapM fun _ => f
def readCase := do
  let p ← manyN readBytes
  let h ← readBytes
  let keys ← manyN readBytes
  let items ← manyN (do return (← readKey,← nextN))
  let gets ← manyN readKey
  let removes ← manyN readKey
  return (p,h,keys,items,gets,removes)
def main : IO Unit := do
  let input ← IO.getStdin
  repeat
    let s ← input.getLine
    if s.isEmpty then break
    let ((p,h,keys,items,gets,removes),rest) := readCase.run ((s.trimAscii.toString.splitOn " ").map String.toNat!)
    if !rest.isEmpty then throw (IO.userError "unread input")
    for (id,i,j) in scan p h do IO.println s!"m {id} {i} {j}"
    for b in keys do IO.println s!"a {ah b}"
    for b in keys do IO.println s!"f {fx b}"
    let mut t : Table := []
    for (k,v) in items do
      IO.println s!"i {lookup t k}"
      t := put t k v
    for k in gets do IO.println s!"g {lookup t k}"
    for k in removes do
      IO.println s!"r {lookup t k}"
      t := erase t k
    for (k,v) in walk t do IO.println s!"w {k} {v}"
    for (lo,hi) in [(-5,5),(0,0),(7,-7),(-4000,0),(3,91)] do
      let entries := between t lo hi
      let value := entries.foldl (fun h (k,v) => w ((h*31+(k % (2^64)).toNat)*31+v)) 0
      IO.println s!"q {lo} {hi} {entries.length} {value}"
    IO.println "."
