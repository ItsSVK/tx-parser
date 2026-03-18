use std::env;
use std::fmt::Write;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

use parser_core::{parse_transaction, parse_transaction_with_rpc};
use serde_json::Value;

struct CliArgs {
    signature: String,
    rpc_url: Option<String>,
    color: ColorMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorMode {
    Auto,
    Always,
    Never,
}

#[tokio::main]
async fn main() -> ExitCode {
    let args = match parse_args(env::args().skip(1)) {
        Ok(Some(args)) => args,
        Ok(None) => return ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            eprintln!();
            print_usage();
            return ExitCode::from(2);
        }
    };

    let result = match args.rpc_url.as_deref() {
        Some(rpc_url) => parse_transaction_with_rpc(&args.signature, rpc_url).await,
        None => parse_transaction(&args.signature).await,
    };

    match result {
        Ok(parsed) => match serde_json::to_value(&parsed)
            .and_then(|value| render_json(&value, args.color.should_color()))
        {
            Ok(output) => {
                print!("{output}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("failed to render parsed transaction: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("failed to parse transaction: {err}");
            ExitCode::FAILURE
        }
    }
}

fn parse_args<I>(args: I) -> Result<Option<CliArgs>, String>
where
    I: IntoIterator<Item = String>,
{
    let mut signature = None;
    let mut rpc_url = None;
    let mut color = ColorMode::Auto;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "-r" | "--rpc-url" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing value for --rpc-url".to_string())?;
                rpc_url = Some(value);
            }
            "--color" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing value for --color".to_string())?;
                color = parse_color_mode(&value)?;
            }
            "--no-color" => color = ColorMode::Never,
            _ if arg.starts_with('-') => {
                return Err(format!("unrecognized option: {arg}"));
            }
            _ => {
                if signature.is_some() {
                    return Err("only one signature may be provided".to_string());
                }
                signature = Some(arg);
            }
        }
    }

    let signature = signature.ok_or_else(|| "missing required signature argument".to_string())?;
    Ok(Some(CliArgs {
        signature,
        rpc_url,
        color,
    }))
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!(
        "  cargo run -p tx-cli -- <SIGNATURE> [--rpc-url <URL>] [--color <auto|always|never>]"
    );
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  cargo run -p tx-cli -- 8h38izfUeEpsqLDassTFNmSW3mPwyx9jvhjr9nfuFws9bmcEh3hP6hkmfRJsXifCnQH3J7gGme4bT5762A4L7HB");
    eprintln!("  cargo run -p tx-cli -- 8h38izfUeEpsqLDassTFNmSW3mPwyx9jvhjr9nfuFws9bmcEh3hP6hkmfRJsXifCnQH3J7gGme4bT5762A4L7HB --rpc-url https://api.mainnet-beta.solana.com");
    eprintln!("  cargo run -p tx-cli -- 8h38izfUeEpsqLDassTFNmSW3mPwyx9jvhjr9nfuFws9bmcEh3hP6hkmfRJsXifCnQH3J7gGme4bT5762A4L7HB --color always");
}

fn parse_color_mode(value: &str) -> Result<ColorMode, String> {
    match value {
        "auto" => Ok(ColorMode::Auto),
        "always" => Ok(ColorMode::Always),
        "never" => Ok(ColorMode::Never),
        _ => Err(format!(
            "invalid value for --color: {value} (expected auto, always, or never)"
        )),
    }
}

impl ColorMode {
    fn should_color(self) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Auto => io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none(),
        }
    }
}

fn render_json(value: &Value, color: bool) -> serde_json::Result<String> {
    let mut output = String::new();
    write_json_value(&mut output, value, 0, color)?;
    output.push('\n');
    Ok(output)
}

fn write_json_value(
    output: &mut String,
    value: &Value,
    indent: usize,
    color: bool,
) -> serde_json::Result<()> {
    match value {
        Value::Null => output.push_str(&style("null", "90", color)),
        Value::Bool(value) => {
            output.push_str(&style(if *value { "true" } else { "false" }, "35", color));
        }
        Value::Number(value) => output.push_str(&style(&value.to_string(), "33", color)),
        Value::String(value) => {
            let string = serde_json::to_string(value)?;
            output.push_str(&style(&string, "32", color));
        }
        Value::Array(values) => write_json_array(output, values, indent, color)?,
        Value::Object(map) => write_json_object(output, map, indent, color)?,
    }

    Ok(())
}

fn write_json_array(
    output: &mut String,
    values: &[Value],
    indent: usize,
    color: bool,
) -> serde_json::Result<()> {
    if values.is_empty() {
        output.push_str("[]");
        return Ok(());
    }

    output.push('[');
    output.push('\n');

    for (index, value) in values.iter().enumerate() {
        output.push_str(&" ".repeat(indent + 2));
        write_json_value(output, value, indent + 2, color)?;
        if index + 1 < values.len() {
            output.push(',');
        }
        output.push('\n');
    }

    output.push_str(&" ".repeat(indent));
    output.push(']');
    Ok(())
}

fn write_json_object(
    output: &mut String,
    map: &serde_json::Map<String, Value>,
    indent: usize,
    color: bool,
) -> serde_json::Result<()> {
    if map.is_empty() {
        output.push_str("{}");
        return Ok(());
    }

    output.push('{');
    output.push('\n');

    for (index, (key, value)) in map.iter().enumerate() {
        output.push_str(&" ".repeat(indent + 2));
        let key = serde_json::to_string(key)?;
        output.push_str(&style(&key, "1;36", color));
        output.push_str(": ");
        write_json_value(output, value, indent + 2, color)?;
        if index + 1 < map.len() {
            output.push(',');
        }
        output.push('\n');
    }

    output.push_str(&" ".repeat(indent));
    output.push('}');
    Ok(())
}

fn style(value: &str, ansi_code: &str, color: bool) -> String {
    if !color {
        return value.to_string();
    }

    let mut styled = String::new();
    let _ = write!(styled, "\x1b[{ansi_code}m{value}\x1b[0m");
    styled
}

#[cfg(test)]
mod tests {
    use super::{parse_args, render_json, ColorMode};
    use serde_json::json;

    #[test]
    fn parses_signature_only() {
        let args = parse_args(vec!["abc123".to_string()]).unwrap().unwrap();
        assert_eq!(args.signature, "abc123");
        assert_eq!(args.rpc_url, None);
        assert_eq!(args.color, ColorMode::Auto);
    }

    #[test]
    fn parses_signature_and_rpc_url() {
        let args = parse_args(vec![
            "abc123".to_string(),
            "--rpc-url".to_string(),
            "https://example.invalid".to_string(),
        ])
        .unwrap()
        .unwrap();

        assert_eq!(args.signature, "abc123");
        assert_eq!(args.rpc_url.as_deref(), Some("https://example.invalid"));
        assert_eq!(args.color, ColorMode::Auto);
    }

    #[test]
    fn parses_color_mode() {
        let args = parse_args(vec![
            "abc123".to_string(),
            "--color".to_string(),
            "always".to_string(),
        ])
        .unwrap()
        .unwrap();

        assert_eq!(args.color, ColorMode::Always);
    }

    #[test]
    fn returns_none_for_help() {
        assert!(parse_args(vec!["--help".to_string()]).unwrap().is_none());
    }

    #[test]
    fn renders_plain_json_without_ansi_codes() {
        let output = render_json(&json!({"hello": "world", "count": 2}), false).unwrap();

        assert!(output.contains("\"hello\": \"world\""));
        assert!(!output.contains("\u{1b}["));
    }

    #[test]
    fn renders_colored_json_with_ansi_codes() {
        let output = render_json(&json!({"hello": "world"}), true).unwrap();

        assert!(output.contains("\u{1b}[1;36m"));
        assert!(output.contains("\u{1b}[32m"));
    }
}
