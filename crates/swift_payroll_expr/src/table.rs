use crate::ast::{walk, Expr, Node, Op};
use crate::error::{Error, Result};
use crate::parse::parse;

/// Rules a table may have: the chain nests one level per rule and evaluation is bounded in depth.
const MAX_RULES: usize = 1000;

/// Whether a cell means "any value".
pub fn is_any(cell: &str) -> bool {
    cell.trim() == "-"
}

/// Replace every `_` with `with`.
fn fill(node: &Node, with: &Node) -> Node {
    let f = |n: &Node| fill(n, with);
    let all = |items: &[Node]| items.iter().map(f).collect::<Vec<_>>();
    match node {
        Node::Ident(name, _) if name == "_" => with.clone(),
        Node::Lit(_) | Node::Ident(..) => node.clone(),
        Node::List(items) => Node::List(all(items)),
        Node::Map(entries) => Node::Map(entries.iter().map(|(k, v)| (f(k), f(v))).collect()),
        Node::Member(inner, key, at) => Node::Member(Box::new(f(inner)), key.clone(), *at),
        Node::Index(a, b, at) => Node::Index(Box::new(f(a)), Box::new(f(b)), *at),
        Node::Call(name, args, at) => Node::Call(name.clone(), all(args), *at),
        Node::Not(inner, at) => Node::Not(Box::new(f(inner)), *at),
        Node::Neg(inner, at) => Node::Neg(Box::new(f(inner)), *at),
        Node::Chain(first, rest) => Node::Chain(Box::new(f(first)), rest.iter().map(|(op, n, at)| (*op, f(n), *at)).collect()),
        Node::And(items) => Node::And(all(items)),
        Node::Or(items) => Node::Or(all(items)),
        Node::Cond(c, a, b) => Node::Cond(Box::new(f(c)), Box::new(f(a)), Box::new(f(b))),
    }
}

/// Turn a decision table into one expression. The rules are tried top to bottom and the first whose cells
/// all hold gives its result.
///
/// Each cell tests the value of its column: `-` accepts anything; a cell using `_` is a condition on the
/// value (`_ >= 10`, `between(_, 5, 9)`); any other cell is a value to compare with (`'A'` means `_ == 'A'`).
/// With no `default`, a value no rule accepts evaluates to `null`.
///
/// # Errors
///
/// A table with no columns or no rules, a rule with the wrong number of cells, or text that is not an
/// expression.
pub fn decision_table(columns: &[&str], rules: &[(Vec<&str>, &str)], default: Option<&str>) -> Result<Expr> {
    if columns.is_empty() || rules.is_empty() {
        return Err(Error::invalid("a decision table needs at least one column and one rule"));
    }
    if rules.len() > MAX_RULES {
        return Err(Error::invalid(format!("a decision table has at most {MAX_RULES} rules")));
    }
    let columns = columns
        .iter()
        .enumerate()
        .map(|(i, c)| parse(c).map(|e| e.root).map_err(|e| Error::invalid(format!("column {}: {e}", i + 1))))
        .collect::<Result<Vec<_>>>()?;

    let mut chain = match default {
        Some(text) => parse(text).map_err(|e| Error::invalid(format!("default: {e}")))?.root,
        None => Node::Lit(crate::Value::Null),
    };
    // Build from the last rule up, so the first rule ends up outermost.
    for (n, (cells, then)) in rules.iter().enumerate().rev() {
        let number = n + 1;
        if cells.len() != columns.len() {
            return Err(Error::invalid(format!("rule {number} has {} cells for {} columns", cells.len(), columns.len())));
        }
        let mut tests = Vec::new();
        for (column, cell) in columns.iter().zip(cells) {
            if is_any(cell) {
                continue;
            }
            let root = parse(cell).map_err(|e| Error::invalid(format!("rule {number}: `{cell}`: {e}")))?.root;
            let mut uses_value = false;
            walk(&root, &mut |node| uses_value |= matches!(node, Node::Ident(name, _) if name == "_"));
            tests.push(if uses_value { fill(&root, column) } else { Node::Chain(Box::new(column.clone()), vec![(Op::Eq, root, 0)]) });
        }
        let then = parse(then).map_err(|e| Error::invalid(format!("rule {number}: result: {e}")))?.root;
        chain = match tests.len() {
            0 => then,
            1 => Node::Cond(Box::new(tests.remove(0)), Box::new(then), Box::new(chain)),
            _ => Node::Cond(Box::new(Node::And(tests)), Box::new(then), Box::new(chain)),
        };
    }
    Ok(Expr { root: chain, source: format!("decision table ({} rules)", rules.len()) })
}
