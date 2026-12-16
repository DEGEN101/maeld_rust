use std::collections::{HashMap, HashSet};

pub mod node;

use crate::formula::FormulaSet;
use node::{Node, NodeKind};

pub struct TableauGraph {
    states: HashMap<usize, Node>,
    prestates: HashMap<usize, Node>,
    single_arrow_map: HashMap<usize, HashSet<(FormulaSet, usize)>>,
    double_arrow_map: HashMap<usize, HashSet<usize>>,
}

impl TableauGraph {
    pub fn new() -> Self {
        TableauGraph {
            states: HashMap::new(),
            prestates: HashMap::new(),
            single_arrow_map: HashMap::new(),
            double_arrow_map: HashMap::new(),
        }
    }

    pub fn add_state(&mut self, parent_id: usize, formula_set: FormulaSet) {
        let node_id = self.states.len();
        let new_state = Node::new(node_id, NodeKind::State, formula_set);

        self.double_arrow_map
            .entry(parent_id)
            .or_default()
            .insert(node_id);
        self.states.insert(node_id, new_state);
    }

    pub fn add_prestate(
        &mut self,
        parent_id: usize,
        formula_set: FormulaSet,
        edge_label: FormulaSet,
    ) {
        let node_id = self.prestates.len();
        let new_prestate = Node::new(node_id, NodeKind::Prestate, formula_set);

        if !self.single_arrow_map.contains_key(&parent_id) {
            self.single_arrow_map.insert(parent_id, HashSet::new());
        }

        self.single_arrow_map
            .entry(parent_id)
            .or_default()
            .insert((edge_label, node_id));
        self.prestates.insert(node_id, new_prestate);
    }

    pub fn get_state(&self, node_id: usize) -> Option<&Node> {
        self.states.get(&node_id)
    }

    pub fn get_prestate(&self, node_id: usize) -> Option<&Node> {
        self.prestates.get(&node_id)
    }

    pub fn remove_state(&mut self, parent_id: usize, node_id: usize) {
        self.states.remove(&node_id);

        self.double_arrow_map
            .entry(parent_id)
            .or_default()
            .remove(&node_id);
    }

    pub fn remove_prestate(&mut self, parent_id: usize, node_id: usize) {
        self.prestates.remove(&node_id);

        self.single_arrow_map
            .entry(parent_id)
            .or_default()
            .retain(|edge| edge.1 != node_id);
    }
}

