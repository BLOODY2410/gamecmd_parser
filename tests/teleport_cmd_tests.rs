use anyhow::Result;
use gamecmd_parser::parse_teleport_cmd;

#[test]
fn ok_teleport_positive_coords() -> Result<()> {
    parse_teleport_cmd("teleport x=10 y=20")?;
    Ok(())
}

#[test]
fn ok_teleport_negative_coords() -> Result<()> {
    parse_teleport_cmd("teleport x=-5 y=42")?;
    Ok(())
}

#[test]
fn fail_missing_axis_letters() {
    assert!(parse_teleport_cmd("teleport 10 20").is_err());
}

#[test]
fn fail_wrong_axis() {
    assert!(parse_teleport_cmd("teleport z=10 y=20").is_err());
}

#[test]
fn ok_teleport_with_spaces_around_equals() -> Result<()> {
    parse_teleport_cmd("teleport x =  10 y    = -20")?;
    Ok(())
}
