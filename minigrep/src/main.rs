use std::{
    env, fs,
    io::{ErrorKind, stdout},
    process,
};

use crossterm::{
    execute,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let config = Config::new(args).unwrap_or_else(|err| {
        match err {
            MiniGrepError::MissingArg(str) => eprintln!("Missing argument {:?}", str),
            _ => eprintln!("Unknown error"),
        }
        process::exit(1);
    });

    let contents = read_file_and_line_number(&config.filename).unwrap_or_else(|err| {
        match err {
            MiniGrepError::FileNotFoundError => eprintln!("File not found!"),
            _ => eprintln!("Unknown error while reading file"),
        }

        process::exit(1)
    });

    let res = search_for(&config.query, &contents);
    let len = res.len();

    println!("Results for \"{}\" in {}\n", config.query, config.filename,);

    for (line_number, content, matches) in res {
        print!("{line_number}\t");

        let mut last_end = 0;

        for (start, end) in matches {
            print!("{}", &content[last_end..start]);

            execute!(
                stdout(),
                SetBackgroundColor(Color::Red),
                Print(&content[start..end]),
                ResetColor
            )?;

            last_end = end;
        }

        println!("{}", &content[last_end..]);
    }

    println!(
        "\n{}/{} line(s) found -> ({}%)",
        len,
        contents.len(),
        calc_percentage(len, contents.len())
    );

    Ok(())
}

fn calc_percentage(p1: usize, p2: usize) -> f64 {
    if p2 == 0 {
        0_f64
    } else {
        ((p1 as f64 / p2 as f64) * 100.00).round()
    }
}

fn read_file_and_line_number(path: &str) -> Result<Vec<(usize, String)>, MiniGrepError> {
    let contents = fs::read_to_string(path).map_err(|err| match err.kind() {
        ErrorKind::NotFound => MiniGrepError::FileNotFoundError,
        _ => MiniGrepError::FileReadError,
    })?;

    let mut res: Vec<(usize, String)> = vec![];
    for (line, content) in contents.lines().enumerate() {
        res.push((line + 1, content.into()));
    }

    Ok(res)
}

/**
Searches for match(es) of query, case insensitive
Returns a Vec of line number, the line content and also an inner Vector containing (usize, usize) which is the start and end index of the matches in the singular line

# Examples

```rs
    let contents = vec![
       (1, "I love Rust.".to_string()),
       (2, "Rust is fast. Rust is fun.".to_string()),
       (3, "Hello, world!".to_string()),
   ];

   let results = search_for("rust", &contents);

   println!("{results:#?}");

   assert_eq!(results.len(), 2)

```
*/
fn search_for(
    query: &str,
    contents: &[(usize, String)],
) -> Vec<(usize, String, Vec<(usize, usize)>)> {
    let query = query.to_lowercase();

    contents
        .iter()
        .filter_map(|(line_number, line)| {
            let line_lower = line.to_lowercase();

            let matches: Vec<(usize, usize)> = line_lower
                .match_indices(&query)
                .map(|(start, matched)| (start, start + matched.len()))
                .collect();

            if matches.is_empty() {
                None
            } else {
                Some((*line_number, line.clone(), matches))
            }
        })
        .collect()
}

struct Config {
    query: String,
    filename: String,
}

#[derive(Debug)]
enum MiniGrepError {
    MissingArg(&'static str),
    FileReadError,
    FileNotFoundError,
}

impl Config {
    fn new(args: Vec<String>) -> Result<Self, MiniGrepError> {
        let query = args
            .get(1)
            .ok_or(MiniGrepError::MissingArg("Query"))?
            .into();
        let filename = args
            .get(2)
            .ok_or(MiniGrepError::MissingArg("Filename"))?
            .into();

        Ok(Config { filename, query })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_creation() {
        let args = vec!["bin-path".into(), "foo".into(), "bar.txt".into()];
        let cfg = Config::new(args).unwrap();

        assert_eq!(cfg.query, "foo");
        assert_eq!(cfg.filename, "bar.txt");
    }

    #[test]
    #[should_panic(expected = "MissingArg(\"Filename\")")]
    fn test_missing_filename() {
        let args = vec!["bin-path".into(), "foo".into()];
        Config::new(args).unwrap();
    }

    #[test]
    fn search_on_empty_content() {
        let query = "test";
        let contents: Vec<(usize, String)> = vec![];

        let res = search_for(query, &contents);

        assert_eq!(res.len(), 0);
    }

    #[test]
    fn search_variant_one() {
        let query = "est";
        let contents: Vec<(usize, String)> = vec![(1, "test".into()), (2, "bestcest".into())];

        let res = search_for(query, &contents);

        assert_eq!(res.len(), 2);
    }

    #[test]
    fn search_variant_two() {
        let query = "est";
        let contents: Vec<(usize, String)> =
            vec![(1, "eTest".into()), (2, "best".into()), (3, "cest".into())];

        let res = search_for(query, &contents);

        assert_eq!(res.len(), 3);
    }

    #[test]
    fn percentage_conversion_test() {
        assert_eq!(calc_percentage(4, 10), 40_f64)
    }

    #[test]
    fn percentage_conversion_test_on_zero() {
        assert_eq!(calc_percentage(0, 0), 0_f64)
    }
}
