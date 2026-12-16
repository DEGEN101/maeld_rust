use std::fmt::Display;

use crate::formula::FormulaSet;

#[derive(Debug, PartialEq, Hash)]
pub enum NodeKind {
    State,
    Prestate,
}

#[derive(Debug)]
pub struct Node {
    _id: usize,
    kind: NodeKind,
    formula_set: FormulaSet,
}

impl Node {
    pub fn new(id: usize, kind: NodeKind, formula_set: FormulaSet) -> Self {
        Self {
            _id: id,
            kind,
            formula_set,
        }
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.formula_set == other.formula_set
    }
}

impl Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            NodeKind::Prestate => write!(f, "Γ{} := {:?}", self._id, self.formula_set),
            NodeKind::State => write!(f, "∆{} := {:?}", self._id, self.formula_set),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom_macros::fml_vec;
    use crate::formula::*;

    #[test]
    fn node_equality() {
        let mut fs1 = FormulaSet::new();
        fs1.insert(Formula::Atom(1));

        let n1 = Node::new(1, NodeKind::State, fs1.clone());
        let n2 = Node::new(2, NodeKind::State, fs1.clone());
        assert_eq!(n1, n2);
    }

    #[test]
    fn node_inequality_node_kind() {
        let mut fs1 = FormulaSet::new();
        fs1.insert(Formula::Atom(1));

        let n1 = Node::new(1, NodeKind::State, fs1.clone());
        let n2 = Node::new(2, NodeKind::Prestate, fs1.clone());
        assert_ne!(n1, n2);
    }

    #[test]
    fn node_inequality_formula_set() {
        let mut fs1 = FormulaSet::new();
        fs1.insert(Formula::Atom(1));

        let mut fs2 = FormulaSet::new();
        fs2.insert(Formula::And(fml_vec![Formula::Atom(2), Formula::Atom(3)]));

        let n1 = Node::new(1, NodeKind::State, fs1.clone());
        let n2 = Node::new(2, NodeKind::Prestate, fs2.clone());
        assert_ne!(n1, n2);
    }

    #[test]
    fn node_equivalent_formula_set() {
        let mut fs1 = FormulaSet::new();
        fs1.insert(Formula::And(fml_vec![Formula::Atom(3), Formula::Atom(2)]));

        let mut fs2 = FormulaSet::new();
        fs2.insert(Formula::And(fml_vec![Formula::Atom(2), Formula::Atom(3)]));

        let n1 = Node::new(1, NodeKind::State, fs1.clone());
        let n2 = Node::new(2, NodeKind::State, fs2.clone());
        assert_eq!(n1, n2);
    }
}
