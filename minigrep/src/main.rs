use std::{env, fs, io::ErrorKind, process};

fn main() {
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

    for (line_number, content) in res {
        println!("{:}\t{:}", line_number, content);
    }

    println!(
        "\n{}/{} line(s) found -> ({}%)",
        len,
        contents.len(),
        calc_percentage(len, contents.len())
    )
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

fn search_for<'a>(query: &str, contents: &'a [(usize, String)]) -> Vec<&'a (usize, String)> {
    contents
        .into_iter()
        .filter(|(_, line)| line.to_lowercase().contains(&query.to_lowercase()))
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
