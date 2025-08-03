use clap::Parser;

#[derive(Parser, Debug)]
#[command(name="echo", about = "echo clone using Rust")]

struct Args {
    #[arg(short='n', long="no-newline")]
    no_newline: bool,

    #[arg(short='e', long="enable-escapes")]
    enable_escapes: bool,

    #[arg(short='E', long="no-escapes", default_value_t=true)]
    no_escapes: bool,

    #[arg(required = true)]
    text: Vec<String>,
}

fn interpret_escapes(input: &str) -> String {
    let mut output: String = String::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&next) = chars.peek() {
                let interpreted = match next {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    '\\' => '\\',
                    '"' => '\"',
                    '\'' => '\'',
                    '0' => '\0',
                    _ => {
                        output.push('\\');
                        continue;
                    }
                };
                chars.next();
                output.push(interpreted);
            }
            else {
                output.push('\\');
            }
        }
        else {
            output.push(c);
        }
    }
    output
}

fn main() {
    let mut args = Args::parse();

    if args.enable_escapes {
        args.no_escapes = false;
    }

    let processed: Vec<String> = args.text.iter().map(|s| 
        if !args.no_escapes {
            interpret_escapes(s)
        }
        else {
            s.to_string()
        }
    ).collect();

    print!("{}", processed.join(" "));
    if !args.no_newline {
        println!();
    }
}