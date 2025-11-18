use pest::Parser;
use pest_derive::Parser;
use thiserror::Error;

#[derive(Parser)]
#[grammar = "src/grammar.pest"]
pub struct GameCmdParser;

#[derive(Debug, Error)]
pub enum ParseError{
    #[error("parse error: {0}")]
    Pest(#[from] pest::error::Error<Rule>),
}

pub fn parse_command(input: &str) -> Result<(), ParseError>{
    GameCmdParser::parse(Rule::command, input)?;
    Ok(())
}

pub fn parse_set_cmd(input: &str) -> Result<(), ParseError>{
    GameCmdParser::parse(Rule::set_cmd, input)?;
    Ok(())
}

pub fn parse_teleport_cmd(input: &str) -> Result<(), ParseError>{
    GameCmdParser::parse(Rule::teleport_cmd, input)?;
    Ok(())
}

pub fn parse_give_cmd(input: &str) -> Result<(), ParseError>{
    GameCmdParser::parse(Rule::give_cmd, input)?;
    Ok(())
}

#[derive(Debug)]
pub struct LineCheck{
    pub line_no: usize,
    pub text: String,
    pub ok: bool,
    pub error_message: Option<String>,
}

pub fn check_commands_in_text(text: &str) -> Vec<LineCheck>{
    let mut result = Vec::new();

    for (idx, line) in text.lines().enumerate(){
        let line_no = idx + 1;
        let trimmed = line.trim();

        if trimmed.is_empty(){
            continue;
        }

        match parse_command(trimmed){
            Ok(()) => result.push(LineCheck{
                line_no,
                text: trimmed.to_string(),
                ok: true,
                error_message: None,
            }),
            Err(err) => result.push(LineCheck{
                line_no,
                text: trimmed.to_string(),
                ok: false,
                error_message: Some(err.to_string()),
            }),
        }
    }
    result
}

pub fn check_commands_in_file(path: &str) -> Result<Vec<LineCheck>, std::io::Error>{
    let content = std::fs::read_to_string(path)?;
    Ok(check_commands_in_text(&content))
}