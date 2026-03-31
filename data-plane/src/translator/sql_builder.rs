use sea_query::{Condition, PostgresQueryBuilder};
use tonic::Status;

use crate::authzpb::{ast_node::Node, comparison_node::Operator, AstNode, ComparisonNode};
use crate::translator::mapping::map_field_to_column;

// Note: To use sea-query dynamically without a specific table enum, we use Custom strings
// combined with safe bind values.

pub fn build_sql_from_ast(ast: &AstNode) -> Result<(String, Vec<String>), Status> {
    let cond = build_condition(ast)?;
    let (sql, values) = cond.build(PostgresQueryBuilder);

    // Convert sea-query values to raw strings for Protobuf response format
    let str_values = values.0.into_iter().map(|v| v.to_string()).collect();

    Ok((sql, str_values))
}

fn build_condition(ast: &AstNode) -> Result<Condition, Status> {
    let node = ast.node.as_ref().ok_or_else(|| Status::invalid_argument("Empty AST Node"))?;

    match node {
        Node::And(and_node) => {
            let mut cond = Condition::all();
            for child in &and_node.children {
                cond = cond.add(build_condition(child)?);
            }
            Ok(cond)
        }
        Node::Or(or_node) => {
            let mut cond = Condition::any();
            for child in &or_node.children {
                cond = cond.add(build_condition(child)?);
            }
            Ok(cond)
        }
        Node::Not(not_node) => {
            if let Some(child) = &not_node.child {
                let inner = build_condition(child)?;
                Ok(Condition::all().not().add(inner))
            } else {
                Err(Status::invalid_argument("Empty Not Node"))
            }
        }
        Node::Comparison(comp) => build_comparison(comp),
    }
}

fn build_comparison(comp: &ComparisonNode) -> Result<Condition, Status> {
    // SECURITY: Map logical field to physical column. Reject unknown fields to prevent SQL injection.
    let _col = map_field_to_column(&comp.field).ok_or_else(|| {
        Status::invalid_argument(format!("Unknown or restricted field: {}", comp.field))
    })?;

    // Since sea-query column traits are complex dynamically, we use Expr::cust
    let col_expr = sea_query::Expr::cust(format!("\"{}\"", _col));
    let op = Operator::try_from(comp.operator).unwrap_or(Operator::Unknown);

    let expr = match op {
        Operator::Eq => col_expr.eq(comp.value.clone()),
        Operator::Neq => col_expr.ne(comp.value.clone()),
        Operator::In => {
            // Need to parse the JSON array into a Vec of bindings
            let values: Vec<String> = serde_json::from_str(&comp.value)
                .map_err(|_| Status::invalid_argument("IN operator requires a JSON array string"))?;
            
            // Generate list of bindings
            col_expr.is_in(values)
        }
        // Numeric parse and bind
        Operator::Gt | Operator::Lt | Operator::Gte | Operator::Lte => {
            let num: f64 = comp.value.parse().map_err(|_| {
                Status::invalid_argument(format!("Numeric operation requires a valid number, got: {}", comp.value))
            })?;

            match op {
                Operator::Gt => col_expr.gt(num),
                Operator::Lt => col_expr.lt(num),
                Operator::Gte => col_expr.gte(num),
                Operator::Lte => col_expr.lte(num),
                _ => unreachable!(),
            }
        }
        Operator::Unknown => return Err(Status::invalid_argument("Unknown comparison operator")),
    };

    Ok(Condition::all().add(expr))
}
