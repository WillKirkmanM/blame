use clap::Parser;

#[derive(Parser)]
#[command(
    version,
    about = "The blame Command Matches Each Line of Text to Its Original Commit and Line Number",
    after_help = "Example  blame a:one b:two"
)]
struct Cli {
    #[arg(
        required = true,
        num_args = 1..,
        allow_negative_numbers = true,
        value_names = ["ID:LINE"],
        action = clap::ArgAction::Set
    )]
    values: Vec<String>,
}

fn evaluate(a: &[String]) -> Result<String, String> {
    if a.is_empty() {
        return Err("Expected ID:LINE...".into());
    }
    let result = a
        .iter()
        .enumerate()
        .map(|(i, x)| {
            x.split_once(':')
                .map(|(id, text)| format!("{id} {} {text}", i + 1))
                .ok_or("Expected id:line")
        })
        .collect::<Result<Vec<_>, _>>()?
        .join("\n");
    Ok(result.to_string())
}

fn main() {
    let cli = Cli::parse();
    match evaluate(&cli.values) {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            evaluate(&["a:one".to_owned(), "b:two".to_owned()]).unwrap(),
            "a 1 one\nb 2 two"
        );
    }

    #[test]
    fn second_case() {
        assert_eq!(evaluate(&["x:hi".to_owned()]).unwrap(), "x 1 hi");
    }

    #[test]
    fn missing_input() {
        assert!(evaluate(&[]).is_err());
    }
}
