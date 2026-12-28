//! Authentic Yamaha DX7 32-Algorithm 6-Operator FM routing topology definitions.
//!
//! Shared between the native `egui` desktop renderer and the 100%-offline HTML5 renderer
//! so dragging `FM Algorithm` (`1..=32`) draws the exact carrier/modulator wiring and
//! feedback loop for every DX7 algorithm.

use serde::Serialize;

/// Visual layout and signal-routing graph for one 6-operator FM algorithm.
#[derive(Debug, Clone, Serialize)]
pub struct FmAlgorithmSpec {
    pub id: u8,
    pub name: &'static str,
    /// 1-based operator indices that feed the audio output bus (carriers).
    pub carriers: &'static [u8],
    /// Directed modulation edges `(modulator_op, target_op)` (1-based).
    pub edges: &'static [(u8, u8)],
    /// 1-based operator index with self-feedback loop.
    pub feedback_op: u8,
    /// Normalized `(col_0_to_5, row_0_to_3)` layout positions for OP 1..=6 (row 3 = bottom carrier bus).
    pub coords: [(u8, u8); 6],
}

/// Returns the authentic Yamaha DX7 topology for algorithm `1..=32` (clamped).
pub fn dx7_algorithm(alg_id: u8) -> &'static FmAlgorithmSpec {
    let idx = alg_id.clamp(1, 32) as usize - 1;
    &DX7_ALGORITHMS[idx]
}

/// Returns all 32 DX7 algorithms serialized as compact JSON for the offline HTML5 editor.
pub fn dx7_algorithms_json() -> String {
    serde_json::to_string(&DX7_ALGORITHMS).unwrap_or_else(|_| "[]".to_string())
}

pub static DX7_ALGORITHMS: [FmAlgorithmSpec; 32] = [
    // Alg 1: (2->1) + (6*->5->4->3)
    FmAlgorithmSpec {
        id: 1, name: "Dual Stack (2 + 4)", carriers: &[1, 3],
        edges: &[(2, 1), (6, 5), (5, 4), (4, 3)], feedback_op: 6,
        coords: [(1, 3), (1, 2), (3, 3), (3, 2), (3, 1), (3, 0)],
    },
    // Alg 2: (2*->1) + (6->5->4->3)
    FmAlgorithmSpec {
        id: 2, name: "Dual Stack (FB Op2)", carriers: &[1, 3],
        edges: &[(2, 1), (6, 5), (5, 4), (4, 3)], feedback_op: 2,
        coords: [(1, 3), (1, 2), (3, 3), (3, 2), (3, 1), (3, 0)],
    },
    // Alg 3: (3->2->1) + (6*->5->4)
    FmAlgorithmSpec {
        id: 3, name: "Twin 3-Op Stacks", carriers: &[1, 4],
        edges: &[(3, 2), (2, 1), (6, 5), (5, 4)], feedback_op: 6,
        coords: [(1, 3), (1, 2), (1, 1), (3, 3), (3, 2), (3, 1)],
    },
    // Alg 4: (3->2->1) + (6->5->4, loop 4->6)
    FmAlgorithmSpec {
        id: 4, name: "Twin 3-Op (Loop FB)", carriers: &[1, 4],
        edges: &[(3, 2), (2, 1), (6, 5), (5, 4)], feedback_op: 6,
        coords: [(1, 3), (1, 2), (1, 1), (3, 3), (3, 2), (3, 1)],
    },
    // Alg 5: Classic E-Piano — 3x 2-Op Stacks (2->1), (4->3), (6*->5)
    FmAlgorithmSpec {
        id: 5, name: "3x 2-Op Pairs (E-Piano)", carriers: &[1, 3, 5],
        edges: &[(2, 1), (4, 3), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (0, 1), (2, 3), (2, 1), (4, 3), (4, 1)],
    },
    // Alg 6: 3x 2-Op Pairs (Loop FB 5-6)
    FmAlgorithmSpec {
        id: 6, name: "3x 2-Op Pairs (Loop)", carriers: &[1, 3, 5],
        edges: &[(2, 1), (4, 3), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (0, 1), (2, 3), (2, 1), (4, 3), (4, 1)],
    },
    // Alg 7: (2->1) + ((4 + 6*->5)->3)
    FmAlgorithmSpec {
        id: 7, name: "Pair + Branched Tree", carriers: &[1, 3],
        edges: &[(2, 1), (4, 3), (6, 5), (5, 3)], feedback_op: 6,
        coords: [(0, 3), (0, 2), (3, 3), (2, 2), (4, 2), (4, 1)],
    },
    // Alg 8: (2->1) + ((4* + 6->5)->3)
    FmAlgorithmSpec {
        id: 8, name: "Pair + Branch (FB Op4)", carriers: &[1, 3],
        edges: &[(2, 1), (4, 3), (6, 5), (5, 3)], feedback_op: 4,
        coords: [(0, 3), (0, 2), (3, 3), (2, 2), (4, 2), (4, 1)],
    },
    // Alg 9: (2*->1) + ((4 + 6->5)->3)
    FmAlgorithmSpec {
        id: 9, name: "Pair + Branch (FB Op2)", carriers: &[1, 3],
        edges: &[(2, 1), (4, 3), (6, 5), (5, 3)], feedback_op: 2,
        coords: [(0, 3), (0, 2), (3, 3), (2, 2), (4, 2), (4, 1)],
    },
    // Alg 10: (3*->2->1) + ((5+6)->4)
    FmAlgorithmSpec {
        id: 10, name: "3-Stack + Dual Mod", carriers: &[1, 4],
        edges: &[(3, 2), (2, 1), (5, 4), (6, 4)], feedback_op: 3,
        coords: [(1, 3), (1, 2), (1, 1), (3, 3), (2, 2), (4, 2)],
    },
    // Alg 11: (3->2->1) + ((5+6*)->4)
    FmAlgorithmSpec {
        id: 11, name: "3-Stack + Dual Mod (FB6)", carriers: &[1, 4],
        edges: &[(3, 2), (2, 1), (5, 4), (6, 4)], feedback_op: 6,
        coords: [(1, 3), (1, 2), (1, 1), (3, 3), (2, 2), (4, 2)],
    },
    // Alg 12: (2*->1) + ((4+5+6)->3)
    FmAlgorithmSpec {
        id: 12, name: "Pair + Triple Mod", carriers: &[1, 3],
        edges: &[(2, 1), (4, 3), (5, 3), (6, 3)], feedback_op: 2,
        coords: [(0, 3), (0, 2), (3, 3), (2, 2), (3, 2), (4, 2)],
    },
    // Alg 13: (2->1) + ((4+5+6*)->3)
    FmAlgorithmSpec {
        id: 13, name: "Pair + Triple Mod (FB6)", carriers: &[1, 3],
        edges: &[(2, 1), (4, 3), (5, 3), (6, 3)], feedback_op: 6,
        coords: [(0, 3), (0, 2), (3, 3), (2, 2), (3, 2), (4, 2)],
    },
    // Alg 14: (2->1) + ((5+6*)->4->3)
    FmAlgorithmSpec {
        id: 14, name: "Pair + Y-Stack", carriers: &[1, 3],
        edges: &[(2, 1), (5, 4), (6, 4), (4, 3)], feedback_op: 6,
        coords: [(0, 3), (0, 2), (3, 3), (3, 2), (2, 1), (4, 1)],
    },
    // Alg 15: (2*->1) + ((5+6)->4->3)
    FmAlgorithmSpec {
        id: 15, name: "Pair + Y-Stack (FB2)", carriers: &[1, 3],
        edges: &[(2, 1), (5, 4), (6, 4), (4, 3)], feedback_op: 2,
        coords: [(0, 3), (0, 2), (3, 3), (3, 2), (2, 1), (4, 1)],
    },
    // Alg 16: Single Carrier Mega-Modulator (2 + 4->3 + 6*->5) -> 1
    FmAlgorithmSpec {
        id: 16, name: "1-Carrier 3-Branch", carriers: &[1],
        edges: &[(2, 1), (4, 3), (3, 1), (6, 5), (5, 1)], feedback_op: 6,
        coords: [(2, 3), (0, 2), (2, 2), (2, 1), (4, 2), (4, 1)],
    },
    // Alg 17: Single Carrier (2* + 4->3 + 6->5) -> 1
    FmAlgorithmSpec {
        id: 17, name: "1-Carrier (FB Op2)", carriers: &[1],
        edges: &[(2, 1), (4, 3), (3, 1), (6, 5), (5, 1)], feedback_op: 2,
        coords: [(2, 3), (0, 2), (2, 2), (2, 1), (4, 2), (4, 1)],
    },
    // Alg 18: Single Carrier Deep Stack (2 + 3* + 6->5->4) -> 1
    FmAlgorithmSpec {
        id: 18, name: "1-Carrier Deep Stack", carriers: &[1],
        edges: &[(2, 1), (3, 1), (6, 5), (5, 4), (4, 1)], feedback_op: 3,
        coords: [(2, 3), (0, 2), (2, 2), (4, 2), (4, 1), (4, 0)],
    },
    // Alg 19: (3->2->1) + (6* -> 4 & 5)
    FmAlgorithmSpec {
        id: 19, name: "3-Stack + Split Fan", carriers: &[1, 4, 5],
        edges: &[(3, 2), (2, 1), (6, 4), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (0, 2), (0, 1), (2, 3), (4, 3), (3, 1)],
    },
    // Alg 20: (3* -> 1 & 2) + ((5+6)->4)
    FmAlgorithmSpec {
        id: 20, name: "Split Pair + Dual Mod", carriers: &[1, 2, 4],
        edges: &[(3, 1), (3, 2), (5, 4), (6, 4)], feedback_op: 3,
        coords: [(0, 3), (1, 3), (0, 1), (3, 3), (2, 1), (4, 1)],
    },
    // Alg 21: (3* -> 1 & 2) + (6 -> 4 & 5)
    FmAlgorithmSpec {
        id: 21, name: "Twin Split Fan (4C)", carriers: &[1, 2, 4, 5],
        edges: &[(3, 1), (3, 2), (6, 4), (6, 5)], feedback_op: 3,
        coords: [(0, 3), (1, 3), (0, 1), (3, 3), (4, 3), (3, 1)],
    },
    // Alg 22: (2->1) + (6* -> 3, 4, 5)
    FmAlgorithmSpec {
        id: 22, name: "Brass / Organ Fan (4C)", carriers: &[1, 3, 4, 5],
        edges: &[(2, 1), (6, 3), (6, 4), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (0, 1), (2, 3), (3, 3), (4, 3), (3, 1)],
    },
    // Alg 23: (1) + (3->2) + (6* -> 4 & 5)
    FmAlgorithmSpec {
        id: 23, name: "1 Pure + Pair + Fan (4C)", carriers: &[1, 2, 4, 5],
        edges: &[(3, 2), (6, 4), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (1, 3), (1, 1), (3, 3), (4, 3), (3, 1)],
    },
    // Alg 24: (1) + (2) + (6* -> 3, 4, 5)
    FmAlgorithmSpec {
        id: 24, name: "2 Pure + Triple Fan (5C)", carriers: &[1, 2, 3, 4, 5],
        edges: &[(6, 3), (6, 4), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (3, 1)],
    },
    // Alg 25: (1) + (2) + (3) + (6* -> 4 & 5)
    FmAlgorithmSpec {
        id: 25, name: "3 Pure + Dual Fan (5C)", carriers: &[1, 2, 3, 4, 5],
        edges: &[(6, 4), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (3, 1)],
    },
    // Alg 26: (1) + (3->2) + ((5+6*)->4)
    FmAlgorithmSpec {
        id: 26, name: "Pure + Pair + Dual Mod", carriers: &[1, 2, 4],
        edges: &[(3, 2), (5, 4), (6, 4)], feedback_op: 6,
        coords: [(0, 3), (1, 3), (1, 1), (3, 3), (2, 1), (4, 1)],
    },
    // Alg 27: (1) + (3*->2) + ((5+6)->4)
    FmAlgorithmSpec {
        id: 27, name: "Pure + Pair (FB3) + Mod", carriers: &[1, 2, 4],
        edges: &[(3, 2), (5, 4), (6, 4)], feedback_op: 3,
        coords: [(0, 3), (1, 3), (1, 1), (3, 3), (2, 1), (4, 1)],
    },
    // Alg 28: (2->1) + (5*->4->3) + (6)
    FmAlgorithmSpec {
        id: 28, name: "Pair + 3-Stack + Pure", carriers: &[1, 3, 6],
        edges: &[(2, 1), (5, 4), (4, 3)], feedback_op: 5,
        coords: [(0, 3), (0, 2), (2, 3), (2, 2), (2, 1), (4, 3)],
    },
    // Alg 29: (1) + (2) + (4->3) + (6*->5)
    FmAlgorithmSpec {
        id: 29, name: "2 Pure + 2 Pairs (4C)", carriers: &[1, 2, 3, 5],
        edges: &[(4, 3), (6, 5)], feedback_op: 6,
        coords: [(0, 3), (1, 3), (2, 3), (2, 1), (4, 3), (4, 1)],
    },
    // Alg 30: (1) + (2) + (5*->4->3) + (6)
    FmAlgorithmSpec {
        id: 30, name: "3 Pure + 3-Stack (4C)", carriers: &[1, 2, 3, 6],
        edges: &[(5, 4), (4, 3)], feedback_op: 5,
        coords: [(0, 3), (1, 3), (2, 3), (2, 2), (2, 1), (4, 3)],
    },
    // Alg 31: (1) + (2) + (3) + (4) + (6*->5)
    FmAlgorithmSpec {
        id: 31, name: "4 Pure + 1 Pair (5C)", carriers: &[1, 2, 3, 4, 5],
        edges: &[(6, 5)], feedback_op: 6,
        coords: [(0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (4, 1)],
    },
    // Alg 32: All 6 Additive Carriers (1 + 2 + 3 + 4 + 5 + 6*)
    FmAlgorithmSpec {
        id: 32, name: "All 6 Additive Organ (6C)", carriers: &[1, 2, 3, 4, 5, 6],
        edges: &[], feedback_op: 6,
        coords: [(0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (5, 3)],
    },
];
