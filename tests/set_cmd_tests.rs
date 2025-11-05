use anyhow::Result;
use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "src/grammar.pest"] 
struct TestParser;

fn parse_set_cmd(input: &str) -> Result<(), pest::error::Error<Rule>> {
    TestParser::parse(Rule::set_cmd, input).map(|_| ())
}

#[test]
fn ok_set_number() -> Result<()> {
    parse_set_cmd("set health = 100")?;
    Ok(())
}

#[test]
fn bad_missing_equals() {
    assert!(parse_set_cmd("set health 100").is_err());
}
