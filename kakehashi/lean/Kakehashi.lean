/-!
# Kakehashi の仕様と定理

**Lean 4.36.0 で検査済み（2026-12-14）。** `lean Kakehashi.lean` がエラーなしで通る。
二つの定理が頼る公理は Lean 標準の `propext`・`Classical.choice`・`Quot.sound` だけで、`sorry` はない（`#print axioms` で確認）。

Rust の検証器（`src/check.rs`）の芯だけを写したもの。ハッシュと Merkle 木の中身は扱わず、
「所属の証明が通った参照」を `ref id true` として抽象化している。
その抽象化が成り立つのは、SHA-256 が衝突を見つけられない、という人間の前提のもとだけである（L4SB の「条件付き」の札）。
-/

namespace Kakehashi

inductive Event where
  | ref (id : String) (ok : Bool)   -- ok = 所属の証明が通り、公開された root と一致した
  | decide (subject : String)
  deriving Repr

/-- `pre`（判断より前のログ）に、本物の参照が `r` について一つでもあるか。 -/
def valid (pre : List Event) (r : String) : Bool :=
  pre.any fun e =>
    match e with
    | .ref id ok => id == r && ok
    | .decide _ => false

/-- 求められた節がすべて、判断より前に、本物の参照としてある。 -/
def satisfied (pre : List Event) (req : List String) : Bool :=
  req.all (valid pre)

/-- 健全性：`satisfied` が真なら、求められた各節について、判断より前に本物の参照がある。
    前提：参照の `ok` が、公式の表への所属を正しく表している（ハッシュの衝突耐性）。 -/
theorem satisfied_sound (pre : List Event) (req : List String)
    (h : satisfied pre req = true) :
    ∀ r ∈ req, ∃ e ∈ pre, e = Event.ref r true := by
  intro r hr
  have h1 : valid pre r = true := by
    unfold satisfied at h
    exact List.all_eq_true.mp h r hr
  unfold valid at h1
  obtain ⟨e, he, hv⟩ := List.any_eq_true.mp h1
  refine ⟨e, he, ?_⟩
  cases e with
  | ref id ok =>
    simp at hv
    obtain ⟨hid, hok⟩ := hv
    subst hid; subst hok; rfl
  | decide s => simp at hv

/-- 完全性：求められた節がすべて、判断より前に本物の参照としてあるなら、`satisfied` は真。 -/
theorem satisfied_complete (pre : List Event) (req : List String)
    (h : ∀ r ∈ req, ∃ e ∈ pre, e = Event.ref r true) :
    satisfied pre req = true := by
  unfold satisfied
  apply List.all_eq_true.mpr
  intro r hr
  obtain ⟨e, he, rfl⟩ := h r hr
  unfold valid
  apply List.any_eq_true.mpr
  exact ⟨Event.ref r true, he, by simp⟩

end Kakehashi
