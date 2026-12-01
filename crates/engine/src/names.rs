//! Document-owned identities. Labels explain a saved pick but do not participate in matching.
use crate::Solid;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SurfaceName {
    pub item: u64,
    pub role: String,
    pub curve: Option<u32>,
    pub parents: Vec<SurfaceName>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PickName {
    /// One surface for a face, the two incident surfaces for an edge (in canonical order).
    pub faces: Vec<SurfaceName>,
    pub description: String,
    // Bitwise storage gives finite millimetre coordinates an exact cache key.
    offset: Option<[u64; 2]>,
}

impl PickName {
    pub fn new(faces: Vec<SurfaceName>, description: String) -> Self {
        Self { faces, description, offset: None }
    }
    pub fn offset(&self) -> Option<[f64; 2]> { self.offset.map(|p| p.map(f64::from_bits)) }
    pub fn set_offset(&mut self, p: [f64; 2]) { self.offset = Some(p.map(f64::to_bits)); }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeTag {
    pub item: u64,
    pub label: String,
    /// Ordered source curves of a single sketch loop, with their document labels.
    pub curves: Vec<(u32, String)>,
    pub loops: Vec<Vec<(u32, String)>>,
    pub picks: Vec<Option<PickName>>,
    /// Only an explicit finishing command asks its worker to capture new names.
    pub capture: bool,
}

impl NodeTag {
    pub fn new(item: u64, label: impl Into<String>) -> Self {
        Self { item, label: label.into(), curves: vec![], loops: vec![], picks: vec![], capture: false }
    }
}

impl Solid {
    pub fn tagged(self, tag: NodeTag) -> Self {
        Self::Tagged { tag: Box::new(tag), solid: Box::new(self) }
    }

    pub(crate) fn has_saved_pick(&self) -> bool {
        let mut todo = vec![self];
        while let Some(s) = todo.pop() {
            match s {
                Self::Tagged { tag, solid } => {
                    if tag.capture || tag.picks.iter().any(Option::is_some) { return true }
                    todo.push(solid);
                }
                Self::Placed { solid, .. } | Self::Fillet { solid, .. } | Self::Chamfer { solid, .. }
                | Self::Shell { solid, .. } | Self::Hole { solid, .. } | Self::Holes { solid, .. }
                | Self::Mirror { solid, .. } | Self::Pattern { solid, .. } => todo.push(solid),
                Self::Boolean { a, tools, .. } => { todo.push(a); todo.extend(tools); }
                _ => {}
            }
        }
        false
    }
}
