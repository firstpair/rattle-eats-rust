def ticket (xs : List String) (i : Nat) (h : i < xs.length) : String :=
  xs[i]

#eval ticket ["tea", "coffee", "tea"] 2 (by decide)
#eval ["tea", "coffee", "tea"][3]?

def total : List Nat → Nat
  | [] => 0
  | x :: xs => x + total xs

def scan (a : Nat) : List Nat → Nat
  | [] => a
  | x :: xs => scan (a + x) xs

theorem scan_eq (xs : List Nat) (a : Nat) :
    scan a xs = a + total xs := by
  induction xs generalizing a with
  | nil => rfl
  | cons x xs ih =>
    change scan (a + x) xs = a + (x + total xs)
    rw [ih (a + x), Nat.add_assoc]

#eval scan 7 [1, 0, 1]
