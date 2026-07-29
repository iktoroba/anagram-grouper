use std::env;
use std::fs;
use std::process::ExitCode;

use anagram_grouper::{filter_min_group, group_words, render};

const USAGE: &str = "usage: anagram <words.txt> [--min-group N]";

struct Options {
    path: String,
    min_group: usize,
}

fn parse_args(args: Vec<String>) -> Result<Options, String> {
    let mut path: Option<String> = None;
    let mut min_group = 2usize;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].clone();
        index += 1;
        if arg == "--min-group" {
            let value = args
                .get(index)
                .ok_or_else(|| "--min-group needs a value".to_string())?;
            index += 1;
            min_group = value
                .parse()
                .map_err(|_| format!("not a number: {value}"))?;
        } else if let Some(value) = arg.strip_prefix("--min-group=") {
            min_group = value
                .parse()
                .map_err(|_| format!("not a number: {value}"))?;
        } else if arg.starts_with('-') && arg != "-" {
            return Err(format!("unknown flag: {arg}"));
        } else if path.is_some() {
            return Err("only one word list is supported".to_string());
        } else {
            path = Some(arg);
        }
    }
    let path = path.ok_or_else(|| USAGE.to_string())?;
    if min_group == 0 {
        return Err("--min-group must be at least 1".to_string());
    }
    Ok(Options { path, min_group })
}

fn run(opts: &Options) -> Result<String, String> {
    let text = fs::read_to_string(&opts.path)
        .map_err(|err| format!("cannot read {}: {err}", opts.path))?;
    let groups = filter_min_group(group_words(text.lines()), opts.min_group);
    Ok(render(&groups))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let opts = match parse_args(args) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    match run(&opts) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(1)
        }
    }
}
