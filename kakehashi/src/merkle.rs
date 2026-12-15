//! 資料の「公式の表」。節ごとに葉を作り、Merkle 木の root を発行元が公開する。
//! 葉と内部ノードのハッシュにドメイン分離の接頭辞を付ける（RFC 6962 の 0x00／0x01 と同じ考え方。第二原像攻撃を防ぐ）。

use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

pub fn leaf_hash(section_id: &str, text: &str) -> Hash {
    let mut h = Sha256::new();
    h.update([0x00]);
    h.update((section_id.len() as u64).to_be_bytes());
    h.update(section_id.as_bytes());
    h.update(text.as_bytes());
    h.finalize().into()
}

pub fn node_hash(l: &Hash, r: &Hash) -> Hash {
    let mut h = Sha256::new();
    h.update([0x01]);
    h.update(l);
    h.update(r);
    h.finalize().into()
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct Step {
    pub sibling: String, // hex
    pub sibling_is_left: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct Proof {
    pub index: usize,
    pub path: Vec<Step>,
}

pub struct Tree {
    levels: Vec<Vec<Hash>>,
}

impl Tree {
    pub fn new(leaves: Vec<Hash>) -> Tree {
        assert!(!leaves.is_empty());
        let mut levels = vec![leaves];
        while levels.last().unwrap().len() > 1 {
            let cur = levels.last().unwrap();
            let mut next = Vec::new();
            for pair in cur.chunks(2) {
                // 奇数個のときは末尾を複製せず、そのまま持ち上げる
                next.push(if pair.len() == 2 { node_hash(&pair[0], &pair[1]) } else { pair[0] });
            }
            levels.push(next);
        }
        Tree { levels }
    }

    pub fn root(&self) -> Hash {
        self.levels.last().unwrap()[0]
    }

    pub fn prove(&self, index: usize) -> Proof {
        let mut idx = index;
        let mut path = Vec::new();
        for level in &self.levels[..self.levels.len() - 1] {
            let sib = idx ^ 1;
            if sib < level.len() {
                path.push(Step { sibling: hex::encode(level[sib]), sibling_is_left: sib < idx });
            }
            idx /= 2;
        }
        Proof { index, path }
    }
}

/// 葉から root までたどり、公開された root と一致するかを確かめる。
pub fn verify(root: &Hash, leaf: &Hash, proof: &Proof) -> bool {
    let mut cur = *leaf;
    for s in &proof.path {
        let Ok(bytes) = hex::decode(&s.sibling) else { return false };
        let Ok(sib): Result<Hash, _> = bytes.try_into() else { return false };
        cur = if s.sibling_is_left { node_hash(&sib, &cur) } else { node_hash(&cur, &sib) };
    }
    &cur == root
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(n: usize) -> (Tree, Vec<Hash>) {
        let leaves: Vec<Hash> = (0..n).map(|i| leaf_hash(&format!("s{i}"), &format!("text{i}"))).collect();
        (Tree::new(leaves.clone()), leaves)
    }

    #[test]
    fn all_leaves_verify_for_many_sizes() {
        for n in 1..20 {
            let (t, leaves) = tree(n);
            for (i, l) in leaves.iter().enumerate() {
                assert!(verify(&t.root(), l, &t.prove(i)), "n={n} i={i}");
            }
        }
    }

    #[test]
    fn tampered_text_does_not_verify() {
        let (t, _) = tree(5);
        let fake = leaf_hash("s2", "改ざんされた本文");
        assert!(!verify(&t.root(), &fake, &t.prove(2)));
    }

    #[test]
    fn proof_for_another_leaf_does_not_verify() {
        let (t, leaves) = tree(8);
        assert!(!verify(&t.root(), &leaves[3], &t.prove(4)));
    }

    #[test]
    fn empty_proof_does_not_verify_a_real_leaf() {
        // 経路が空のとき、葉のハッシュそのものが root と一致する場合だけ通る。
        // 2 枚以上の表では、本物の葉が root と一致することはない。
        let (t, leaves) = tree(4);
        assert!(!verify(&t.root(), &leaves[0], &Proof { index: 0, path: vec![] }));
    }

    #[test]
    fn internal_node_cannot_pose_as_a_leaf_text() {
        // 内部ノードのハッシュを「本文」として葉を作っても、先頭の接頭辞が違うので root には届かない
        let (t, leaves) = tree(2);
        let inner = node_hash(&leaves[0], &leaves[1]);
        let fake = leaf_hash("s0", &hex::encode(inner));
        assert!(!verify(&t.root(), &fake, &t.prove(0)));
    }
}
