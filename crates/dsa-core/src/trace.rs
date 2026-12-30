use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceKind {
    #[serde(rename = "array_1d")]
    Array1D,
    #[serde(rename = "grid_2d")]
    Grid2D,
    LinearNode,
    TreeHeapTrie,
    Graph,
    RecursionTree,
}

impl TraceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Array1D => "array_1d",
            Self::Grid2D => "grid_2d",
            Self::LinearNode => "linear_node",
            Self::TreeHeapTrie => "tree_heap_trie",
            Self::Graph => "graph",
            Self::RecursionTree => "recursion_tree",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "array_1d" => Some(Self::Array1D),
            "grid_2d" => Some(Self::Grid2D),
            "linear_node" => Some(Self::LinearNode),
            "tree_heap_trie" => Some(Self::TreeHeapTrie),
            "graph" => Some(Self::Graph),
            "recursion_tree" => Some(Self::RecursionTree),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LineMap {
    pub cpp: usize,
    pub c: usize,
    pub py: usize,
    pub java: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct StepMeta {
    pub step_index: usize,
    pub narration: String,
    #[serde(default)]
    pub variables: BTreeMap<String, serde_json::Value>,
    pub line_map: LineMap,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trace {
    #[serde(rename = "array_1d")]
    Array1D(Array1DTrace),
    #[serde(rename = "grid_2d")]
    Grid2D(Grid2DTrace),
    LinearNode(LinearNodeTrace),
    TreeHeapTrie(TreeHeapTrieTrace),
    Graph(GraphTrace),
    RecursionTree(RecursionTreeTrace),
}

impl Trace {
    pub fn kind(&self) -> TraceKind {
        match self {
            Self::Array1D(_) => TraceKind::Array1D,
            Self::Grid2D(_) => TraceKind::Grid2D,
            Self::LinearNode(_) => TraceKind::LinearNode,
            Self::TreeHeapTrie(_) => TraceKind::TreeHeapTrie,
            Self::Graph(_) => TraceKind::Graph,
            Self::RecursionTree(_) => TraceKind::RecursionTree,
        }
    }

    pub fn step_count(&self) -> usize {
        match self {
            Self::Array1D(t) => t.steps.len(),
            Self::Grid2D(t) => t.steps.len(),
            Self::LinearNode(t) => t.steps.len(),
            Self::TreeHeapTrie(t) => t.steps.len(),
            Self::Graph(t) => t.steps.len(),
            Self::RecursionTree(t) => t.steps.len(),
        }
    }

    pub fn step_meta(&self, step: usize) -> Option<&StepMeta> {
        match self {
            Self::Array1D(t) => t.steps.get(step).map(|s| &s.meta),
            Self::Grid2D(t) => t.steps.get(step).map(|s| &s.meta),
            Self::LinearNode(t) => t.steps.get(step).map(|s| &s.meta),
            Self::TreeHeapTrie(t) => t.steps.get(step).map(|s| &s.meta),
            Self::Graph(t) => t.steps.get(step).map(|s| &s.meta),
            Self::RecursionTree(t) => t.steps.get(step).map(|s| &s.meta),
        }
    }

    pub fn line_maps(&self) -> Vec<&LineMap> {
        match self {
            Self::Array1D(t) => t.steps.iter().map(|s| &s.meta.line_map).collect(),
            Self::Grid2D(t) => t.steps.iter().map(|s| &s.meta.line_map).collect(),
            Self::LinearNode(t) => t.steps.iter().map(|s| &s.meta.line_map).collect(),
            Self::TreeHeapTrie(t) => t.steps.iter().map(|s| &s.meta.line_map).collect(),
            Self::Graph(t) => t.steps.iter().map(|s| &s.meta.line_map).collect(),
            Self::RecursionTree(t) => t.steps.iter().map(|s| &s.meta.line_map).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Array1DStep {
    #[serde(flatten)]
    pub meta: StepMeta,
    #[serde(default)]
    pub array: Vec<i64>,
    #[serde(default)]
    pub active: Vec<usize>,
    #[serde(default)]
    pub compare: Option<[usize; 2]>,
    #[serde(default)]
    pub markers: BTreeMap<String, usize>,
    #[serde(default)]
    pub aux: Option<Vec<i64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Array1DTrace {
    #[serde(default)]
    pub steps: Vec<Array1DStep>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grid2DStep {
    #[serde(flatten)]
    pub meta: StepMeta,
    #[serde(default)]
    pub grid: Vec<Vec<i64>>,
    #[serde(default)]
    pub active: Vec<[usize; 2]>,
    #[serde(default)]
    pub visited: Vec<[usize; 2]>,
    #[serde(default)]
    pub path: Vec<[usize; 2]>,
    #[serde(default)]
    pub frontier: Vec<[usize; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grid2DTrace {
    #[serde(default)]
    pub steps: Vec<Grid2DStep>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinearNode {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub next: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinearNodeStep {
    #[serde(flatten)]
    pub meta: StepMeta,
    #[serde(default)]
    pub nodes: Vec<LinearNode>,
    #[serde(default)]
    pub active: Option<usize>,
    #[serde(default)]
    pub visited: Vec<usize>,
    #[serde(default)]
    pub pointers: BTreeMap<String, Option<usize>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinearNodeTrace {
    #[serde(default)]
    pub steps: Vec<LinearNodeStep>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisNode {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub parent: Option<usize>,
    #[serde(default)]
    pub children: Vec<usize>,
    #[serde(default)]
    pub edge_labels: Vec<String>,
    #[serde(default)]
    pub value: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeHeapTrieStep {
    #[serde(flatten)]
    pub meta: StepMeta,
    #[serde(default)]
    pub nodes: Vec<VisNode>,
    #[serde(default)]
    pub root: Option<usize>,
    #[serde(default)]
    pub active: Option<usize>,
    #[serde(default)]
    pub highlighted: Vec<usize>,
    #[serde(default)]
    pub compare: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeHeapTrieTrace {
    #[serde(default)]
    pub steps: Vec<TreeHeapTrieStep>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: usize,
    pub to: usize,
    #[serde(default)]
    pub weight: Option<i32>,
    #[serde(default)]
    pub directed: bool,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphStep {
    #[serde(flatten)]
    pub meta: StepMeta,
    #[serde(default)]
    pub nodes: Vec<GraphNode>,
    #[serde(default)]
    pub edges: Vec<GraphEdge>,
    #[serde(default)]
    pub visited: Vec<usize>,
    #[serde(default)]
    pub frontier: Vec<usize>,
    #[serde(default)]
    pub active_node: Option<usize>,
    #[serde(default)]
    pub active_edge: Option<usize>,
    #[serde(default)]
    pub distances: Vec<Option<i64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphTrace {
    #[serde(default)]
    pub steps: Vec<GraphStep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameState {
    Pending,
    Active,
    Returned,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecursionFrame {
    pub id: String,
    #[serde(default)]
    pub parent: Option<usize>,
    pub label: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub return_value: Option<String>,
    pub state: FrameState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecursionTreeStep {
    #[serde(flatten)]
    pub meta: StepMeta,
    #[serde(default)]
    pub frames: Vec<RecursionFrame>,
    #[serde(default)]
    pub active: Option<usize>,
    #[serde(default)]
    pub call_stack: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecursionTreeTrace {
    #[serde(default)]
    pub steps: Vec<RecursionTreeStep>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;

    fn meta(step_index: usize) -> StepMeta {
        StepMeta {
            step_index,
            narration: format!("step {step_index}"),
            variables: BTreeMap::from([("x".to_string(), json!(step_index))]),
            line_map: LineMap {
                cpp: 10,
                c: 11,
                py: 12,
                java: 13,
            },
        }
    }

    #[test]
    fn trace_kind_strings_roundtrip() {
        let kinds = [
            (TraceKind::Array1D, "array_1d"),
            (TraceKind::Grid2D, "grid_2d"),
            (TraceKind::LinearNode, "linear_node"),
            (TraceKind::TreeHeapTrie, "tree_heap_trie"),
            (TraceKind::Graph, "graph"),
            (TraceKind::RecursionTree, "recursion_tree"),
        ];
        for (kind, name) in kinds {
            assert_eq!(kind.as_str(), name);
            assert_eq!(TraceKind::parse(name), Some(kind));
        }
        assert_eq!(TraceKind::parse("nope"), None);
    }

    #[test]
    fn serde_roundtrip_array1d() {
        let trace = Trace::Array1D(Array1DTrace {
            steps: vec![Array1DStep {
                meta: meta(0),
                array: vec![3, 1, 2],
                active: vec![1],
                compare: Some([0, 1]),
                markers: BTreeMap::from([("pivot".to_string(), 1)]),
                aux: Some(vec![1]),
            }],
        });
        assert_roundtrip(&trace, "array_1d", "array");
    }

    #[test]
    fn serde_roundtrip_grid2d() {
        let trace = Trace::Grid2D(Grid2DTrace {
            steps: vec![Grid2DStep {
                meta: meta(0),
                grid: vec![vec![1, 2], vec![3, 4]],
                active: vec![[0, 1]],
                visited: vec![[0, 0]],
                path: vec![[0, 0], [0, 1]],
                frontier: vec![[1, 0]],
            }],
        });
        assert_roundtrip(&trace, "grid_2d", "grid");
    }

    #[test]
    fn serde_roundtrip_linear_node() {
        let trace = Trace::LinearNode(LinearNodeTrace {
            steps: vec![LinearNodeStep {
                meta: meta(0),
                nodes: vec![
                    LinearNode {
                        id: "n0".to_string(),
                        label: "1".to_string(),
                        next: Some(1),
                    },
                    LinearNode {
                        id: "n1".to_string(),
                        label: "2".to_string(),
                        next: None,
                    },
                ],
                active: Some(0),
                visited: vec![0],
                pointers: BTreeMap::from([("curr".to_string(), Some(0))]),
            }],
        });
        assert_roundtrip(&trace, "linear_node", "nodes");
    }

    #[test]
    fn serde_roundtrip_tree_heap_trie() {
        let trace = Trace::TreeHeapTrie(TreeHeapTrieTrace {
            steps: vec![TreeHeapTrieStep {
                meta: meta(0),
                nodes: vec![
                    VisNode {
                        id: "r".to_string(),
                        label: "5".to_string(),
                        parent: None,
                        children: vec![1],
                        edge_labels: vec!["0".to_string()],
                        value: Some(5),
                    },
                    VisNode {
                        id: "c".to_string(),
                        label: "3".to_string(),
                        parent: Some(0),
                        children: vec![],
                        edge_labels: vec![],
                        value: Some(3),
                    },
                ],
                root: Some(0),
                active: Some(0),
                highlighted: vec![1],
                compare: vec![0, 1],
            }],
        });
        assert_roundtrip(&trace, "tree_heap_trie", "nodes");
    }

    #[test]
    fn serde_roundtrip_graph() {
        let trace = Trace::Graph(GraphTrace {
            steps: vec![GraphStep {
                meta: meta(0),
                nodes: vec![
                    GraphNode {
                        id: "a".to_string(),
                        label: "A".to_string(),
                        x: 1.5,
                        y: 2.5,
                    },
                    GraphNode {
                        id: "b".to_string(),
                        label: "B".to_string(),
                        x: 3.0,
                        y: 4.0,
                    },
                ],
                edges: vec![GraphEdge {
                    from: 0,
                    to: 1,
                    weight: Some(7),
                    directed: true,
                    label: Some("e".to_string()),
                }],
                visited: vec![0],
                frontier: vec![1],
                active_node: Some(0),
                active_edge: Some(0),
                distances: vec![Some(0), Some(7)],
            }],
        });
        assert_roundtrip(&trace, "graph", "nodes");
    }

    #[test]
    fn serde_roundtrip_recursion_tree() {
        let trace = Trace::RecursionTree(RecursionTreeTrace {
            steps: vec![RecursionTreeStep {
                meta: meta(0),
                frames: vec![
                    RecursionFrame {
                        id: "f0".to_string(),
                        parent: None,
                        label: "f(3)".to_string(),
                        args: vec!["3".to_string()],
                        return_value: None,
                        state: FrameState::Active,
                    },
                    RecursionFrame {
                        id: "f1".to_string(),
                        parent: Some(0),
                        label: "f(2)".to_string(),
                        args: vec!["2".to_string()],
                        return_value: Some("2".to_string()),
                        state: FrameState::Returned,
                    },
                ],
                active: Some(0),
                call_stack: vec![0, 1],
            }],
        });
        assert_roundtrip(&trace, "recursion_tree", "frames");
    }

    fn assert_roundtrip(trace: &Trace, kind: &str, visual: &str) {
        let value = serde_json::to_value(trace).expect("serialize");
        assert_eq!(value["kind"], kind);
        let step = &value["steps"][0];
        for key in ["step_index", "narration", "variables", "line_map", "meta"] {
            if key == "meta" {
                assert!(step.get(key).is_none(), "meta should be flattened");
            } else {
                assert!(step.get(key).is_some(), "missing key {key}");
            }
        }
        assert!(step.get(visual).is_some(), "missing visual key {visual}");
        let back: Trace = serde_json::from_value(value).expect("deserialize");
        assert_eq!(&back, trace);
        assert_eq!(back.kind().as_str(), kind);
        assert_eq!(back.step_count(), 1);
        assert_eq!(
            back.step_meta(0),
            Some(&trace.step_meta(0).unwrap().clone())
        );
        assert_eq!(back.line_maps().len(), 1);
    }

    #[test]
    fn unknown_kind_fails() {
        let bad = json!({"kind": "mystery", "steps": []});
        assert!(serde_json::from_value::<Trace>(bad).is_err());
    }

    #[test]
    fn frame_state_is_snake_case() {
        assert_eq!(
            serde_json::to_string(&FrameState::Pending).unwrap(),
            "\"pending\""
        );
        assert_eq!(
            serde_json::to_string(&FrameState::Active).unwrap(),
            "\"active\""
        );
        assert_eq!(
            serde_json::to_string(&FrameState::Returned).unwrap(),
            "\"returned\""
        );
    }

    #[test]
    fn helper_methods_cover_multiple_steps() {
        let trace = Trace::Array1D(Array1DTrace {
            steps: vec![
                Array1DStep {
                    meta: meta(0),
                    array: vec![1],
                    active: vec![],
                    compare: None,
                    markers: BTreeMap::new(),
                    aux: None,
                },
                Array1DStep {
                    meta: meta(1),
                    array: vec![1],
                    active: vec![],
                    compare: None,
                    markers: BTreeMap::new(),
                    aux: None,
                },
            ],
        });
        assert_eq!(trace.step_count(), 2);
        assert_eq!(trace.step_meta(0).unwrap().step_index, 0);
        assert_eq!(trace.step_meta(1).unwrap().step_index, 1);
        assert!(trace.step_meta(2).is_none());
        let maps = trace.line_maps();
        assert_eq!(maps.len(), 2);
        assert_eq!(maps[0].py, 12);
        assert_eq!(maps[1].cpp, 10);
    }
}
