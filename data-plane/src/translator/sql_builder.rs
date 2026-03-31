use tonic::Status;

use crate::authzpb::{ast_node::Node, comparison_node::Operator, AstNode, ComparisonNode};
use crate::translator::mapping::map_field_to_column;

const MAX_AST_DEPTH: usize = 64;

pub fn build_sql_from_ast(ast: &AstNode) -> Result<(String, Vec<String>), Status> {
    let mut params = Vec::new();
    let sql = build_condition_sql(ast, &mut params, 0)?;
    Ok((sql, params))
}

fn build_condition_sql(ast: &AstNode, params: &mut Vec<String>, depth: usize) -> Result<String, Status> {
    if depth > MAX_AST_DEPTH {
        return Err(Status::invalid_argument("AST is too deeply nested"));
    }

    let node = ast.node.as_ref().ok_or_else(|| Status::invalid_argument("Empty AST Node"))?;

    match node {
        Node::And(and_node) => {
            if and_node.children.is_empty() {
                return Err(Status::invalid_argument("AND node requires at least one child"));
            }

            let mut clauses = Vec::with_capacity(and_node.children.len());
            for child in &and_node.children {
                clauses.push(build_condition_sql(child, params, depth + 1)?);
            }

            Ok(format!("({})", clauses.join(" AND ")))
        }
        Node::Or(or_node) => {
            if or_node.children.is_empty() {
                return Err(Status::invalid_argument("OR node requires at least one child"));
            }

            let mut clauses = Vec::with_capacity(or_node.children.len());
            for child in &or_node.children {
                clauses.push(build_condition_sql(child, params, depth + 1)?);
            }

            Ok(format!("({})", clauses.join(" OR ")))
        }
        Node::Not(not_node) => {
            if let Some(child) = &not_node.child {
                let inner = build_condition_sql(child, params, depth + 1)?;
                Ok(format!("(NOT {})", inner))
            } else {
                Err(Status::invalid_argument("Empty Not Node"))
            }
        }
        Node::Comparison(comp) => build_comparison_sql(comp, params),
    }
}

fn build_comparison_sql(comp: &ComparisonNode, params: &mut Vec<String>) -> Result<String, Status> {
    // SECURITY: Map logical field to physical column. Reject unknown fields to prevent SQL injection.
    let col = map_field_to_column(&comp.field).ok_or_else(|| {
        Status::invalid_argument(format!("Unknown or restricted field: {}", comp.field))
    })?;

    let op = Operator::try_from(comp.operator).unwrap_or(Operator::Unknown);

    let sql = match op {
        Operator::Eq => {
            let placeholder = push_param(params, comp.value.clone());
            format!("\"{}\" = {}", col, placeholder)
        }
        Operator::Neq => {
            let placeholder = push_param(params, comp.value.clone());
            format!("\"{}\" <> {}", col, placeholder)
        }
        Operator::In => {
            let values: Vec<String> = serde_json::from_str(&comp.value)
                .map_err(|_| Status::invalid_argument("IN operator requires a JSON array string"))?;

            if values.is_empty() {
                return Err(Status::invalid_argument("IN operator requires a non-empty array"));
            }

            let placeholders = values
                .into_iter()
                .map(|v| push_param(params, v))
                .collect::<Vec<_>>()
                .join(", ");

            format!("\"{}\" IN ({})", col, placeholders)
        }
        Operator::Gt | Operator::Lt | Operator::Gte | Operator::Lte => {
            let numeric_value: f64 = comp.value.parse().map_err(|_| {
                Status::invalid_argument(format!("Numeric operation requires a valid number, got: {}", comp.value))
            })?;

            let placeholder = push_param(params, numeric_value.to_string());
            match op {
                Operator::Gt => format!("\"{}\" > {}", col, placeholder),
                Operator::Lt => format!("\"{}\" < {}", col, placeholder),
                Operator::Gte => format!("\"{}\" >= {}", col, placeholder),
                Operator::Lte => format!("\"{}\" <= {}", col, placeholder),
                _ => unreachable!(),
            }
        }
        Operator::Unknown => return Err(Status::invalid_argument("Unknown comparison operator")),
    };

    Ok(format!("({})", sql))
}

fn push_param(params: &mut Vec<String>, value: String) -> String {
    params.push(value);
    format!("${}", params.len())
}

#[cfg(test)]
mod tests {
    use crate::authzpb::{
        ast_node::Node,
        comparison_node::Operator,
        AstNode,
        AndNode,
        ComparisonNode,
    };

    use super::build_sql_from_ast;

    #[test]
    fn builds_sql_for_and_expression() {
        let ast = AstNode {
            node: Some(Node::And(AndNode {
                children: vec![
                    AstNode {
                        node: Some(Node::Comparison(ComparisonNode {
                            field: "owner".to_string(),
                            operator: Operator::Eq as i32,
                            value: "u-123".to_string(),
                        })),
                    },
                    AstNode {
                        node: Some(Node::Comparison(ComparisonNode {
                            field: "amount".to_string(),
                            operator: Operator::Gt as i32,
                            value: "100".to_string(),
                        })),
                    },
                ],
            })),
        };

        let (sql, params) = build_sql_from_ast(&ast).expect("expected SQL to be generated");

        assert!(sql.contains("\"user_id\" = $1"));
        assert!(sql.contains("\"transaction_amount\" > $2"));
        assert_eq!(params, vec!["u-123".to_string(), "100".to_string()]);
    }

    #[test]
    fn rejects_unknown_field() {
        let ast = AstNode {
            node: Some(Node::Comparison(ComparisonNode {
                field: "unsupported".to_string(),
                operator: Operator::Eq as i32,
                value: "x".to_string(),
            })),
        };

        let result = build_sql_from_ast(&ast);
        assert!(result.is_err());
    }

    #[test]
    fn rejects_overly_deep_ast() {
        fn nested_not(depth: usize) -> AstNode {
            if depth == 0 {
                return AstNode {
                    node: Some(Node::Comparison(ComparisonNode {
                        field: "owner".to_string(),
                        operator: Operator::Eq as i32,
                        value: "u-1".to_string(),
                    })),
                };
            }

            AstNode {
                node: Some(Node::Not(Box::new(crate::authzpb::NotNode {
                    child: Some(Box::new(nested_not(depth - 1))),
                }))),
            }
        }

        let result = build_sql_from_ast(&nested_not(80));
        assert!(result.is_err());
    }
}
