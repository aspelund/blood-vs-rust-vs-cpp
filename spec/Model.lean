import Std
/- Observable records for trusted inputs. Byte strings are lists of naturals in [0,255].
   No implementation tree, trie, memory representation or timing enters the model. -/
namespace Model
abbrev Bytes := List Nat
abbrev Table := List (Int × Nat)

def lookup (t : Table) (k : Int) : Nat :=
  match t with
  | [] => 0
  | (x,v)::xs => if x = k then v else lookup xs k

def erase (t : Table) (k : Int) := t.filter (fun p => p.1 != k)
def put (t : Table) (k : Int) (v : Nat) := (k,v) :: erase t k
def walk (t : Table) := t.mergeSort (fun a b => decide (a.1 ≤ b.1))
def between (t : Table) (lo hi : Int) := (walk t).filter fun p => lo ≤ p.1 && p.1 ≤ hi

theorem read_after_write (t : Table) (k : Int) (v : Nat) :
    lookup (put t k v) k = v := by simp [put,lookup]
theorem removed (t : Table) (k : Int) : lookup (erase t k) k = 0 := by
  induction t with
  | nil => rfl
  | cons p ps ih =>
    obtain ⟨x,v⟩ := p
    by_cases h : x = k <;> simp [erase,lookup,h] at ih ⊢ <;> assumption
theorem unchanged (t : Table) (k j : Int) (h : j ≠ k) :
    lookup (erase t k) j = lookup t j := by
  induction t with
  | nil => rfl
  | cons p ps ih =>
    obtain ⟨x,v⟩ := p
    by_cases e : x = k
    · subst x; simp [erase,lookup,Ne.symm h] at ih ⊢; exact ih
    · simp [erase,lookup,e] at ih ⊢; rw [ih]
theorem reversed_empty (t : Table) (lo hi : Int) (h : hi < lo) :
    between t lo hi = [] := by
  apply List.eq_nil_iff_forall_not_mem.mpr
  intro p hp
  simp [between] at hp
  omega

def hit (hay pat : Bytes) (start stop : Nat) : Bool :=
  start < stop && stop ≤ hay.length && (hay.drop start).take (stop-start) == pat
theorem within {h p : Bytes} {i j : Nat} (e : hit h p i j = true) :
    i < j ∧ j ≤ h.length := by simp [hit] at e; exact e.1

def matchesAt (pats : List Bytes) (hay : Bytes) (stop : Nat) :=
  (List.range stop).flatMap fun i =>
    (pats.zipIdx).filterMap fun (p,id) =>
      if hit hay p i stop then some (id,i,stop) else none

def scan (pats : List Bytes) (hay : Bytes) :=
  (List.range (hay.length+1)).flatMap (matchesAt pats hay)
example : scan [[1],[1,1],[1]] [1,1] =
  [(0,0,1),(2,0,1),(1,0,2),(0,1,2),(2,1,2)] := by decide

-- Functional compatibility for one Hasher.write of 0..31 bytes on 64-bit LE.
def modulus : Nat := 2^64
def w (x : Nat) := x % modulus
theorem bounded (x : Nat) : w x < 2^64 := Nat.mod_lt _ (by decide)
def mix (x y : Nat) := w (x*y) ^^^ (x*y / modulus)
def rol (x n : Nat) := w ((x <<< n) ||| (x >>> (64-n)))
def le (b : Bytes) := b.foldr (fun x y => x + 256*y) 0
def ends (b : Bytes) (n : Nat) := (le (b.take n), le (b.drop (b.length-n)))
def shortA (b : Bytes) :=
  if b.length ≥ 9 then ends b 8 else if b.length ≥ 4 then ends b 4 else
  (le (b.take 2),b.getLast?.getD 0)
def update (s : Nat) (p : Nat × Nat) :=
  rol (w (s+0x452821e638d01377) ^^^ mix (p.1 ^^^ 0xc0ac29b7c97c50dd) (p.2 ^^^ 0x3f84d5b5b5470917)) 23
def ah (b : Bytes) :=
  let init := w ((0xbe5466cf34e90c6c+b.length)*6364136223846793005)
  let s := if b.length ≤ 16 then update init (shortA b) else
    update (update init (ends (b.drop (b.length-16)) 8)) (ends (b.take 16) 8)
  rol (mix s 0x452821e638d01377) (s%64)
def fx (b : Bytes) :=
  let a := 0x243f6a8885a308d3
  let c := 0x13198a2e03707344
  let n := b.length
  let (x,y) := if n ≤ 16 then
    let (u,v) := if n ≥ 8 then ends b 8 else if n ≥ 4 then ends b 4 else
      (b.head?.getD 0, (b.getLast?.getD 0)*256 + b[n/2]?.getD 0)
    (a ^^^ u,c ^^^ v)
  else
    let (i,j) := ends (b.take 16) 8
    let (u,v) := ends (b.drop (n-16)) 8
    (c ^^^ u,mix (a ^^^ i) (0xa4093822299f31d0 ^^^ j) ^^^ v)
  rol (w ((mix x y ^^^ n)*0xf1357aea2e62a9c5)) 26
end Model
