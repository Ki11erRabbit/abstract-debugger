use tree_sitter::{Query, QueryCursor};

fn main() {
    let language = pepegsitter::go::language();
    let mut tree_sitter = tree_sitter::Parser::new();
    tree_sitter.set_language(&language).unwrap();

    let args = std::env::args().collect::<Vec<String>>();
    
    let src = std::fs::read_to_string(&args[1]).unwrap();

    let tree = tree_sitter.parse(&src, None).unwrap();
    
    let root_node = tree.root_node();
    let query_string = r#"
    (function_declaration
  name: (identifier) @func.name)
  "#;

    let query = Query::new(pepegsitter::go::language(), query_string).unwrap();
    
    let mut cursor = QueryCursor::new();
    let matches = cursor.matches(&query, root_node, src.as_bytes());
    
    
}
