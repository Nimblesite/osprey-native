//! Regions by key, told by each frame ([NATIVE-HOST-RENDER], [NATIVE-SHM-NODES]): a region keeps the
//! component tree the frame told it, a region whose tree did not change keeps the same tree rather
//! than being built again, and the theme a frame tells is held for the renderer. Nothing here is
//! application state: the session lives in the application's library.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::rows::Shown;
use crate::tree::{self, Frame, Theme, Tree};

/// One region's current tree.
#[derive(Debug, Clone)]
pub struct Region {
    pub node: Arc<Tree>,
}

/// Every region the last frame told, in key order, with its theme.
#[derive(Debug, Clone, Default)]
pub struct Regions {
    regions: BTreeMap<String, Region>,
    theme: Option<Theme>,
    /// Whether the last frame told components; a frame of plain view rows is drawn by the row view.
    told: bool,
}

impl Regions {
    /// An empty host: no region and no theme, as before the application's first frame.
    pub fn new() -> Self {
        Self {
            told: true,
            ..Self::default()
        }
    }

    /// Keeps the regions of one checked frame, refusing the frame whole when it draws something
    /// this host cannot ([UI-PROTOCOL]); the last good regions stay.
    pub fn adopt(&mut self, shown: &Shown) -> Result<(), String> {
        let Some(frame) = tree::frame(shown)? else {
            self.told = shown.controls.is_empty();
            return Ok(());
        };
        self.told = true;
        let Frame {
            theme,
            regions: told,
        } = frame;
        if theme != self.theme {
            self.theme = theme;
        }
        self.regions = self.kept(told);
        Ok(())
    }

    /// The frame's regions, each reusing the tree it already held when it did not change.
    fn kept(&self, told: Vec<(String, Tree)>) -> BTreeMap<String, Region> {
        told.into_iter()
            .map(|(key, node)| {
                let node = match self.regions.get(&key) {
                    Some(unchanged) if *unchanged.node == node => unchanged.node.clone(),
                    _ => Arc::new(node),
                };
                (key, Region { node })
            })
            .collect()
    }

    /// The key of the detached region in the current frame, when one was drawn.
    pub fn detached(&self) -> Option<String> {
        self.regions
            .keys()
            .find(|key| key.starts_with("window:"))
            .cloned()
    }

    /// The region drawn under `key`, if the frame told it.
    pub fn get(&self, key: &str) -> Option<&Region> {
        self.regions.get(key)
    }

    /// The theme the frames told; later frames leave an unchanged one alone.
    pub fn theme(&self) -> Option<&Theme> {
        self.theme.as_ref()
    }

    /// Whether the last frame told components, rather than only plain view rows.
    pub fn told(&self) -> bool {
        self.told
    }
}

#[cfg(test)]
mod tests {
    use super::{Frame, Regions, Tree};
    use crate::tree::fixtures::{record, text};
    use std::sync::Arc;

    fn frame(node: Tree) -> Frame {
        Frame {
            theme: None,
            regions: vec![("root".to_owned(), node)],
        }
    }

    /// A root frame whose tree is a `kind` component with one other member.
    fn framed(kind: &str) -> Frame {
        frame(record(&[("kind", text(kind)), ("other", Tree::Whole(1))]))
    }

    /// Whether the root still holds the tree `first` names.
    fn same_root(regions: &Regions, first: &Arc<Tree>) -> bool {
        Arc::ptr_eq(first, &regions.get("root").expect("the root").node)
    }

    /// A region whose tree did not change is left untouched; a changed one is replaced.
    #[test]
    fn a_region_whose_tree_did_not_change_keeps_its_tree() {
        let mut regions = Regions::new();
        let one = framed("stack");
        regions.regions = regions.kept(one.regions.clone());
        let first = regions.get("root").expect("the root").node.clone();
        regions.regions = regions.kept(one.regions);
        assert!(same_root(&regions, &first));
        let two = framed("screen");
        regions.regions = regions.kept(two.regions);
        assert!(!same_root(&regions, &first));
    }

    /// Only a region keyed `window:` is drawn in a window of its own.
    #[test]
    fn a_detached_region_is_the_one_keyed_as_a_window() {
        let mut regions = Regions::new();
        regions.regions = regions.kept(vec![("root".to_owned(), text("main"))]);
        assert_eq!(regions.detached(), None);
        regions.regions = regions.kept(vec![("root".to_owned(), text("main")), ("window:patch".to_owned(), text("patch"))]);
        assert_eq!(regions.detached().as_deref(), Some("window:patch"));
    }
}
