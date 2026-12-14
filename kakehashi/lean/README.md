# lean/

`Kakehashi.lean`：検証器の芯（「求められた節を、判断より前に、本物の参照として見たか」）の仕様と、健全性・完全性の定理。

**Lean 4.36.0 で検査済み（2026-12-14）。** 定理は `sorry` を使っておらず、頼る公理は Lean 標準の三つ（`propext`・`Classical.choice`・`Quot.sound`）だけ。
ただし、証明したのは抽象化したモデル（`ref id ok`）についてで、Rust の実装そのものではない。`ok` が所属を正しく表すことは、SHA-256 の衝突耐性という前提に残る。
Rust 側では、同じ仕様との一致を 20000 本のランダムなログで確かめている（`tests/spec.rs`）。これはテストであって、証明ではない。

検査のしかた：`lean Kakehashi.lean`（elan で Lean 4 を入れる）。公理の確認は、末尾に `#print axioms Kakehashi.satisfied_sound` を足して通す。
