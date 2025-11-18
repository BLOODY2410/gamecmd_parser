use anyhow::Result;
use gamecmd_parser::parse_give_cmd;

#[test]
fn ok_give_item_with_amount() -> Result<()> {
    parse_give_cmd("give sword amount=2")?;
    Ok(())
}

#[test]
fn ok_give_item_with_big_amount() -> Result<()> {
    parse_give_cmd("give mega_potion amount=999")?;
    Ok(())
}

#[test]
fn fail_missing_amount_keyword() {
    assert!(parse_give_cmd("give sword 2").is_err());
}

#[test]
fn fail_non_numeric_amount() {
    assert!(parse_give_cmd("give sword amount=two").is_err());
}
