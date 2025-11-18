use anyhow::Result;
use gamecmd_parser::parse_command;

#[test]
fn parses_various_valid_commands() -> Result<()> {
    parse_command("set health = 100")?;
    parse_command("teleport x=10 y=20")?;
    parse_command("give gold amount=500")?;
    Ok(())
}

#[test]
fn rejects_unknown_command() {
    assert!(parse_command("dance salsa").is_err());
}
