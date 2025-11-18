use anyhow::Result;
use gamecmd_parser::parse_set_cmd;

#[test]
fn ok_set_number() -> Result<()> {
    parse_set_cmd("set health = 100")?;
    Ok(())
}

#[test]
fn ok_set_string() -> Result<()> {
    parse_set_cmd("set player_name = \"Artem\"")?;
    Ok(())
}

#[test]
fn fail_missing_equals() {
    assert!(parse_set_cmd("set health 100").is_err());
}

#[test]
fn fail_invalid_identifier() {
    assert!(parse_set_cmd("set 123health = 100").is_err());
}

#[test]
fn ok_set_ident_value() -> Result<()> {
    parse_set_cmd("set difficulty = hard")?;
    Ok(())
}

#[test]
fn ok_set_negative_int() -> Result<()> {
    parse_set_cmd("set offset = -42")?;
    Ok(())
}

#[test]
fn ok_set_string_with_spaces() -> Result<()> {
    parse_set_cmd("set welcome_message = \" Hello,  hero!\"")?;
    Ok(())
}

#[test]
fn fail_unclosed_string() {
    assert!(parse_set_cmd("set msg = \"Hello").is_err());
}