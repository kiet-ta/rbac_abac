use std::collections::HashMap;

use crate::authzpb::{AstNode, ast_node::Node, comparison_node::Operator, ComparisonNode};

pub fn evaluate_ast(ast: &AstNode, context: &HashMap<String, String>) -> bool {
    // If no node is provided, default to false
    let node = match &ast.node {
        Some(n) => n,
        None => return false,
    };

    match node {
        Node::And(and_node) => {
            if and_node.children.is_empty() {
                return false;
            }
            and_node.children.iter().all(|child| evaluate_ast(child, context))
        }
        
        Node::Or(or_node) => {
            if or_node.children.is_empty() {
                return false;
            }
            or_node.children.iter().any(|child| evaluate_ast(child, context))
        }
        
        Node::Not(not_node) => {
            if let Some(child) = &not_node.child {
                !evaluate_ast(child, context)
            } else {
                false
            }
        }
        
        Node::Comparison(comp) => {
            evaluate_comparison(comp, context)
        }
    }
}

fn evaluate_comparison(comp: &ComparisonNode, context: &HashMap<String, String>) -> bool {
    let ctx_value_str = match context.get(&comp.field) {
        Some(val) => val,
        None => return false, // Field not provided in context
    };

    let op = Operator::try_from(comp.operator).unwrap_or(Operator::Unknown);

    // Fast path: string comparisons
    match op {
        Operator::Eq => ctx_value_str == &comp.value,
        Operator::Neq => ctx_value_str != &comp.value,
        Operator::In => {
            // Assume comp.value is a JSON array string e.g., "[\"admin\", \"editor\"]"
            if let Ok(allowed_values) = serde_json::from_str::<Vec<String>>(&comp.value) {
                allowed_values.contains(ctx_value_str)
            } else {
                false
            }
        }
        // Numeric comparisons
        Operator::Gt | Operator::Lt | Operator::Gte | Operator::Lte => {
            let ctx_num: f64 = match ctx_value_str.parse() {
                Ok(n) => n,
                Err(_) => return false,
            };
            let tgt_num: f64 = match comp.value.parse() {
                Ok(n) => n,
                Err(_) => return false,
            };

            match op {
                Operator::Gt => ctx_num > tgt_num,
                Operator::Lt => ctx_num < tgt_num,
                Operator::Gte => ctx_num >= tgt_num,
                Operator::Lte => ctx_num <= tgt_num,
                _ => false,
            }
        }
        Operator::Unknown => false,
    }
}
