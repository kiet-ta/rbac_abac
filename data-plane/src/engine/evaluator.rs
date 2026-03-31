use std::collections::HashMap;

use crate::authzpb::{AstNode, ast_node::Node, comparison_node::Operator, ComparisonNode};

const MAX_AST_DEPTH: usize = 64;

pub fn evaluate_ast(ast: &AstNode, context: &HashMap<String, String>) -> bool {
    evaluate_ast_with_depth(ast, context, 0)
}

fn evaluate_ast_with_depth(ast: &AstNode, context: &HashMap<String, String>, depth: usize) -> bool {
    if depth > MAX_AST_DEPTH {
        return false;
    }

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
            and_node
                .children
                .iter()
                .all(|child| evaluate_ast_with_depth(child, context, depth + 1))
        }
        
        Node::Or(or_node) => {
            if or_node.children.is_empty() {
                return false;
            }
            or_node
                .children
                .iter()
                .any(|child| evaluate_ast_with_depth(child, context, depth + 1))
        }
        
        Node::Not(not_node) => {
            if let Some(child) = &not_node.child {
                !evaluate_ast_with_depth(child, context, depth + 1)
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
            // Supports mixed scalar arrays, e.g. ["admin", 42, true]
            if let Ok(allowed_values) = serde_json::from_str::<Vec<serde_json::Value>>(&comp.value) {
                allowed_values.iter().any(|value| match value {
                    serde_json::Value::String(s) => s == ctx_value_str,
                    serde_json::Value::Number(_) | serde_json::Value::Bool(_) | serde_json::Value::Null => {
                        value.to_string() == *ctx_value_str
                    }
                    _ => false,
                })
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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::authzpb::{
        ast_node::Node,
        comparison_node::Operator,
        AstNode,
        ComparisonNode,
        AndNode,
        NotNode,
        OrNode,
    };

    use super::evaluate_ast;

    fn comparison(field: &str, op: Operator, value: &str) -> AstNode {
        AstNode {
            node: Some(Node::Comparison(ComparisonNode {
                field: field.to_string(),
                operator: op as i32,
                value: value.to_string(),
            })),
        }
    }

    #[test]
    fn evaluates_and_or_not_correctly() {
        let ast = AstNode {
            node: Some(Node::And(AndNode {
                children: vec![
                    comparison("role", Operator::Eq, "admin"),
                    AstNode {
                        node: Some(Node::Not(Box::new(NotNode {
                            child: Some(Box::new(comparison("status", Operator::Eq, "disabled"))),
                        }))),
                    },
                ],
            })),
        };

        let mut ctx = HashMap::new();
        ctx.insert("role".to_string(), "admin".to_string());
        ctx.insert("status".to_string(), "active".to_string());

        assert!(evaluate_ast(&ast, &ctx));

        ctx.insert("status".to_string(), "disabled".to_string());
        assert!(!evaluate_ast(&ast, &ctx));
    }

    #[test]
    fn evaluates_in_for_string_and_number_scalars() {
        let ast_string = comparison("role", Operator::In, "[\"admin\", \"editor\"]");
        let ast_number = comparison("tier", Operator::In, "[1, 2, 3]");

        let mut ctx = HashMap::new();
        ctx.insert("role".to_string(), "editor".to_string());
        ctx.insert("tier".to_string(), "2".to_string());

        assert!(evaluate_ast(&ast_string, &ctx));
        assert!(evaluate_ast(&ast_number, &ctx));
    }

    #[test]
    fn evaluates_numeric_comparisons() {
        let ast = AstNode {
            node: Some(Node::Or(OrNode {
                children: vec![
                    comparison("amount", Operator::Gt, "100"),
                    comparison("quota", Operator::Gte, "5"),
                ],
            })),
        };

        let mut ctx = HashMap::new();
        ctx.insert("amount".to_string(), "50".to_string());
        ctx.insert("quota".to_string(), "5".to_string());

        assert!(evaluate_ast(&ast, &ctx));
    }

    #[test]
    fn denies_overly_deep_ast() {
        fn nested_and(depth: usize) -> AstNode {
            if depth == 0 {
                return comparison("role", Operator::Eq, "admin");
            }

            AstNode {
                node: Some(Node::And(AndNode {
                    children: vec![nested_and(depth - 1)],
                })),
            }
        }

        let mut ctx = HashMap::new();
        ctx.insert("role".to_string(), "admin".to_string());

        let deep_ast = nested_and(80);
        assert!(!evaluate_ast(&deep_ast, &ctx));
    }
}
