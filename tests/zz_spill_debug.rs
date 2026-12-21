#[test]
#[ignore]
fn spill_debug() {
    use ultimate_basic::compiler::*;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/compiler.ub");
    let src = std::fs::read_to_string(&path).unwrap();
    // the same front end as compile_with_path, roughly: lex, parse with includes
    let r = compile_with_path(&src, &CompileOptions::default(), Some(&path));
    println!("errors {:?}", r.errors);
    let toks = lexer::Lexer::new(&src).tokenize();
    let mut p = parser::Parser::new_with_base(toks, path.parent().unwrap().to_path_buf());
    let a = ast::flatten_blocks(p.parse());
    let an = spill::analyse(&a);
    match an {
        None => println!("analyse: None"),
        Some(an) => println!("candidates {}", an.candidate_count()),
    }
}
