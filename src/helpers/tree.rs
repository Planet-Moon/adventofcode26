use anyhow::Result;
use itertools::Itertools;
use std::{
    cmp::Eq,
    collections::HashMap,
    fmt::{Debug, Display},
    hash::Hash,
    ops::Deref,
};

pub(crate) type NodeId = uuid::Uuid;

#[derive(Debug, Clone)]
pub(crate) struct Node<T> {
    id: NodeId,
    data: T,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Self {
            id: NodeId::new_v4(),
            data,
        }
    }

    pub(crate) fn id(&self) -> NodeId {
        self.id
    }

    pub(crate) fn data(&self) -> &T {
        &self.data
    }

    pub(crate) fn data_mut(&mut self) -> &mut T {
        &mut self.data
    }
}

#[derive(Debug, PartialEq, Clone)]
pub(crate) struct Edge<T> {
    connection: EdgeConnection,
    data: T,
}

impl<T> Edge<T> {
    pub(crate) fn new(connection: EdgeConnection, data: T) -> Self {
        Self { connection, data }
    }

    pub(crate) fn parent(&self) -> NodeId {
        self.connection.parent_node
    }

    pub(crate) fn child(&self) -> NodeId {
        self.connection.child_node
    }

    pub(crate) fn data(&self) -> &T {
        &self.data
    }

    pub(crate) fn data_mut(&mut self) -> &mut T {
        &mut self.data
    }

    pub(crate) fn data_replace(&mut self, data: T) -> T {
        std::mem::replace(&mut self.data, data)
    }
}

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
struct EdgeConnection {
    parent_node: NodeId,
    child_node: NodeId,
}

#[derive(Debug, Clone)]
pub(crate) struct Tree<TN, TE> {
    root_node: NodeId,
    nodes: HashMap<uuid::Uuid, Node<TN>>,
    edges: HashMap<EdgeConnection, Edge<TE>>,
}

#[derive(Debug, Clone)]
pub(crate) enum GetParentNodeError {
    NodeNotFound,
    IsRoot,
}

impl<TN, TE> Tree<TN, TE> {
    pub(crate) fn new(root_data: TN) -> Self {
        let root_node = Node::new(root_data);
        let root_node_id = root_node.id();
        let mut nodes = HashMap::new();
        nodes.insert(root_node_id.clone(), root_node);
        Self {
            root_node: root_node_id,
            nodes: nodes,
            edges: HashMap::new(),
        }
    }

    pub(crate) fn get_root(&self) -> &Node<TN> {
        self.nodes.get(&self.root_node).unwrap()
    }

    pub(crate) fn get_root_mut(&mut self) -> &mut Node<TN> {
        self.nodes.get_mut(&self.root_node).unwrap()
    }

    pub(crate) fn get_node(&self, node_id: NodeId) -> Option<&Node<TN>> {
        self.nodes.get(&node_id)
    }

    pub(crate) fn get_children(&self, parent: NodeId) -> Vec<NodeId> {
        self.edges
            .keys()
            .filter_map(|connection| {
                if connection.parent_node == parent {
                    Some(connection.child_node)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    }

    pub(crate) fn has_children(&self, parent: NodeId) -> bool {
        self.edges
            .keys()
            .find(|connection| connection.parent_node == parent)
            .is_some()
    }

    pub(crate) fn get_parent(
        &self,
        node: NodeId,
    ) -> std::result::Result<NodeId, GetParentNodeError> {
        if node == self.root_node {
            Err(GetParentNodeError::IsRoot)
        } else {
            self.edges
                .keys()
                .find_map(|connection| {
                    if connection.child_node == node {
                        Some(connection.parent_node)
                    } else {
                        None
                    }
                })
                .ok_or(GetParentNodeError::NodeNotFound)
        }
    }
}

impl<TN, TE> Tree<TN, TE>
where
    TN: Debug,
    TE: Debug,
{
    pub(crate) fn add_node(&mut self, parent: NodeId, node: TN, edge: TE) -> Result<NodeId> {
        let node = Node::new(node);
        let id = node.id();
        self.nodes.insert(id, node);
        let connection = EdgeConnection {
            parent_node: parent,
            child_node: id,
        };
        self.edges
            .insert(connection.clone(), Edge::new(connection, edge));
        Ok(id)
    }

    pub(crate) fn get_edge(&self, parent_node: NodeId, child_node: NodeId) -> Option<&Edge<TE>> {
        self.edges.iter().find_map(|(connection, edge)| {
            if parent_node == connection.parent_node && child_node == connection.child_node {
                Some(edge)
            } else {
                None
            }
        })
    }

    pub(crate) fn get_edges_from_root(
        &self,
        node: NodeId,
    ) -> Result<Vec<&Edge<TE>>, GetParentNodeError> {
        let mut edges = vec![];
        let mut current_node = node;

        while current_node != self.root_node {
            let parent_node = self.get_parent(current_node)?;
            edges.push(self.get_edge(parent_node, current_node).unwrap());
            current_node = parent_node;
        }
        Ok(edges.into_iter().rev().collect_vec())
    }
}
impl<TN, TE> Tree<TN, TE>
where
    TN: Debug,
    TE: Debug,
{
    pub(crate) fn find_longest_branch(&self) -> usize {
        let mut max_depth = 0;
        let mut stack = vec![(self.root_node, 0)];

        while let Some((node, depth)) = stack.pop() {
            if self.has_children(node) {
                for child in self.get_children(node) {
                    stack.push((child, depth + 1));
                }
            } else {
                max_depth = max_depth.max(depth);
            }
        }
        max_depth
    }
}

fn recursive_print<TN, TE>(tree: &Tree<TN, TE>, node: NodeId, indent_lvl: u32) -> String
where
    TN: Debug,
    TE: Debug + PartialEq + Eq + Hash,
{
    let t: String = (0..indent_lvl).map(|_| "\t").collect();

    let new_lvl = indent_lvl + 1;
    let s = tree
        .get_children(node)
        .iter()
        .map(|c| recursive_print(tree, *c, new_lvl))
        .join("\n");
    let current_node = tree.get_node(node).unwrap();
    let edge_str = {
        if let Ok(parent) = tree.get_parent(node) {
            let edge_to_parent = tree.get_edge(parent, node).unwrap();
            format!("{:?} -> ", edge_to_parent)
        } else {
            "".to_string()
        }
    };
    if s.is_empty() {
        format!("{}{}{:?}", t, edge_str, current_node)
    } else {
        format!("{}{}{:?}\n{}", t, edge_str, current_node, s)
    }
}

impl<TN, TE> Display for Tree<TN, TE>
where
    TN: Debug,
    TE: Debug + PartialEq + Eq + Hash,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Root: {:?}", self.root_node)?;
        writeln!(f, "{}", recursive_print(self, self.root_node, 0))?;
        Ok(())
    }
}

#[cfg(test)]
mod tree_test {
    use super::*;

    #[derive(Debug)]
    struct Data {
        name: &'static str,
        value: i32,
    }

    #[test]
    fn creation() {
        let mut tree = Tree::<Data, ()>::new(Data {
            name: "root",
            value: 1,
        });
        let test1 = tree
            .add_node(
                tree.get_root().id(),
                Data {
                    name: "test1",
                    value: 2,
                },
                (),
            )
            .unwrap();
        let test2 = tree
            .add_node(
                tree.get_root().id(),
                Data {
                    name: "test2",
                    value: 3,
                },
                (),
            )
            .unwrap();
        let test11 = tree
            .add_node(
                test1,
                Data {
                    name: "test11",
                    value: 4,
                },
                (),
            )
            .unwrap();
        let test111 = tree
            .add_node(
                test11,
                Data {
                    name: "test111",
                    value: 5,
                },
                (),
            )
            .unwrap();

        println!("Tree: {}", tree);
        assert_eq!(tree.get_parent(test1).unwrap(), tree.get_root().id());
        assert_eq!(tree.get_parent(test2).unwrap(), tree.get_root().id());
        assert_eq!(tree.get_parent(test11).unwrap(), test1);
        assert_eq!(tree.get_parent(test111).unwrap(), test11);
        let root_children = tree.get_children(tree.get_root().id());
        assert!(root_children.contains(&test1));
        assert!(root_children.contains(&test2));
        let test1_children = tree.get_children(test1);
        assert!(test1_children.contains(&test11));

        let edges_from_root_to_test111 = tree.get_edges_from_root(test111);
        println!(
            "Edges from root to test111: {:?}",
            edges_from_root_to_test111
        );
        assert!(edges_from_root_to_test111.is_ok());
        let edges_from_root_to_test111 = edges_from_root_to_test111.unwrap();
        assert_eq!(edges_from_root_to_test111.len(), 3);
        assert_eq!(
            edges_from_root_to_test111,
            vec![
                tree.get_edge(tree.get_root().id(), test1).unwrap(),
                tree.get_edge(test1, test11).unwrap(),
                tree.get_edge(test11, test111).unwrap()
            ]
        );

        assert_eq!(tree.find_longest_branch(), 3);
        // assert!(false);
    }
}
